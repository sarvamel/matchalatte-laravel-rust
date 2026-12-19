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

        let outcome: laravel::Result<()> = db::transaction(async |_tx: &mut Transaction<'_>| {
            for (line, item) in &adjustments {
                Ledger::new()
                    .apply(
                        ApplyStock::new(item, &location, line.difference, "stocktake")
                            .idempotency_key(format!("matchalatte:stocktake:{session_id}:line:{key}:{}", line.id)),
                    )
                    .await?;
            }

            update!(Stocktake::query().filter(Stocktake::id.eq(session_id)) {
                status: "closed".to_owned(),
                closed_at: Some(closed_at),
            })
            .await?;

            Ok(())
        })
        .await;

        resolve(outcome)?;

        let session = Stocktake::query()
            .filter(Stocktake::id.eq(stocktake_id.get()))
            .first()
            .await
            .map_err(db_error)?
            .ok_or(CafeError::NotFound {
                entity: "stocktake",
                id: stocktake_id.get(),
            })?;

        let view = stocktake_view(&session, lines);

        StocktakeClosed {
            stocktake: view.clone(),
        }
        .dispatch()
        .await
        .map_err(db_error)?;

        Ok(view)
    }
}
