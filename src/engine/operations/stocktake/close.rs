//! Closes a stocktake session and posts every variance through the ledger.

use laravel::db::{self, Transaction};
use laravel::model::update;
use laravel::time::Timestamp;

use jambubiji_laravel::{ApplyStock, Ledger};

use super::ledger::ledger_key;
use super::view::{stocktake_lines, stocktake_view};
use crate::engine::convert::db_error;
use crate::engine::operations::{Operations, resolve};
use crate::events::StocktakeClosed;
use crate::models::Stocktake;
use crate::structs::{CafeError, CafeResult, ItemId, StocktakeId, StocktakeView};

impl Operations {
    /// Closes a stocktake session and posts every variance through the ledger.
    ///
    /// Closing an already closed session returns it unchanged, so a retried
    /// close does not post the variance twice.
    pub async fn close_stocktake(&self, stocktake_id: StocktakeId, idempotency_key: &str) -> CafeResult<StocktakeView> {
        let session = Stocktake::query()
            .filter(Stocktake::id.eq(stocktake_id.get()))
            .first()
            .await
            .map_err(db_error)?
            .ok_or(CafeError::NotFound {
                entity: "stocktake",
                id: stocktake_id.get(),
            })?;

        let lines = stocktake_lines(session.id).await?;

        if session.status == "closed" {
            return Ok(stocktake_view(&session, lines));
        }

        let location = format!("outlet:{}", session.outlet_key);
        let mut adjustments = Vec::new();

        for line in &lines {
            if line.difference == 0 {
                continue;
            }

            let item_id = ItemId::new(line.item_id);
            let ledger_key = ledger_key(item_id).await?;

            adjustments.push((line, ledger_key));
        }

        let closed_at: Timestamp = laravel::now().into();
        let session_id = session.id;
        let key = idempotency_key.to_owned();

        // Claim the session first with a conditional update: only the caller
        // that flips open -> closed posts the variances and dispatches the
        // closed event. A concurrent close with a different key loses the
        // claim, posts nothing, and returns the closed session unchanged.
        let outcome: laravel::Result<bool> = db::transaction(async |_tx: &mut Transaction<'_>| {
            let claimed = update!(Stocktake::query()
                .filter(Stocktake::id.eq(session_id))
                .filter(Stocktake::status.eq("open")) {
                status: "closed".to_owned(),
                closed_at: Some(closed_at),
            })
            .await?;

            if claimed == 0 {
                return Ok(false);
            }

            for (line, item) in &adjustments {
                Ledger::new()
                    .apply(
                        ApplyStock::new(item, &location, line.difference, "stocktake")
                            .idempotency_key(format!("matchalatte:stocktake:{session_id}:line:{key}:{}", line.id)),
                    )
                    .await?;
            }

            Ok(true)
        })
        .await;

        let claimed = resolve(outcome)?;

        let session = Stocktake::query()
            .filter(Stocktake::id.eq(stocktake_id.get()))
            .first()
            .await
            .map_err(db_error)?
            .ok_or(CafeError::NotFound {
                entity: "stocktake",
                id: stocktake_id.get(),
            })?;

        if !claimed && session.status != "closed" {
            return Err(CafeError::Backend {
                operation: "stocktake close",
                message: format!("stocktake {session_id} was not claimed and is not closed"),
            });
        }

        let view = stocktake_view(&session, lines);

        if claimed {
            StocktakeClosed {
                stocktake: view.clone(),
            }
            .dispatch()
            .await
            .map_err(db_error)?;
        }

        Ok(view)
    }
}
