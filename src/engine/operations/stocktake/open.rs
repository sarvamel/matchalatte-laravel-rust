//! Opens a stocktake session with the expected quantity per item.

use laravel::db::{self, Transaction};
use laravel::model::create;
use laravel::time::Timestamp;

use super::ledger::expected_quantity;
use super::view::{stocktake_lines, stocktake_view};
use crate::engine::convert::db_error;
use crate::engine::operations::{Operations, resolve};
use crate::models::{Stocktake, StocktakeLine};
use crate::structs::{CafeError, CafeResult, NewStocktake, StocktakeCount, StocktakeView};

impl Operations {
    /// Opens a stocktake session and records the expected quantity per item.
    ///
    /// Only one session may be open at an outlet. Expected quantities come from
    /// the ledger owner; nothing is posted until the session closes.
    pub async fn open_stocktake(&self, input: NewStocktake) -> CafeResult<StocktakeView> {
        if let Some(existing) = Stocktake::query()
            .filter(Stocktake::key.eq(input.key.as_str()))
            .first()
            .await
            .map_err(db_error)?
        {
            let lines = stocktake_lines(existing.id).await?;

            return Ok(stocktake_view(&existing, lines));
        }

        validate_counts(&input.counts)?;

        let already_open = Stocktake::query()
            .filter(Stocktake::outlet_key.eq(input.outlet_key.as_str()))
            .filter(Stocktake::status.eq("open"))
            .exists()
            .await
            .map_err(db_error)?;

        if already_open {
            return Err(CafeError::Conflict {
                message: format!("outlet `{}` already has an open stocktake", input.outlet_key),
            });
        }

        let location = format!("outlet:{}", input.outlet_key);
        let mut counted = Vec::with_capacity(input.counts.len());

        for count in &input.counts {
            let expected = expected_quantity(count, &location).await?;
            counted.push((count, expected));
        }

        let opened_at: Timestamp = laravel::now().into();
        let key = input.key.clone();
        let outlet_key = input.outlet_key.clone();

        let outcome: laravel::Result<(Stocktake, Vec<StocktakeLine>)> =
            db::transaction(async |_tx: &mut Transaction<'_>| {
                let session = create!(Stocktake {
                    key,
                    outlet_key,
                    status: "open".to_owned(),
                    opened_at,
                    closed_at: None,
                    ..
                })
                .await?;

                let mut lines = Vec::with_capacity(counted.len());

                for (count, expected) in &counted {
                    let line = create!(StocktakeLine {
                        stocktake_id: session.id,
                        item_id: count.item_id.get(),
                        expected_quantity: *expected,
                        counted_quantity: count.counted_quantity,
                        difference: count.counted_quantity - *expected,
                        ..
                    })
                    .await?;

                    lines.push(line);
                }

                Ok((session, lines))
            })
            .await;

        match resolve(outcome) {
            Ok((session, lines)) => Ok(stocktake_view(&session, lines)),
            Err(error) => {
                // The database enforces one open stocktake per outlet. A
                // concurrent open that passed the query check above loses the
                // insert race and lands here; report it as the same conflict.
                let winner = Stocktake::query()
                    .filter(Stocktake::outlet_key.eq(input.outlet_key.as_str()))
                    .filter(Stocktake::status.eq("open"))
                    .exists()
                    .await
                    .map_err(db_error)?;

                if winner {
                    Err(CafeError::Conflict {
                        message: format!("outlet `{}` already has an open stocktake", input.outlet_key),
                    })
                } else {
                    Err(error)
                }
            }
        }
    }
}

fn validate_counts(counts: &[StocktakeCount]) -> Result<(), CafeError> {
    if counts.is_empty() {
        return Err(CafeError::InvalidInput {
            field: "counts",
            message: "a stocktake needs at least one item".to_owned(),
        });
    }

    let mut seen = std::collections::HashSet::with_capacity(counts.len());

    for count in counts {
        if !seen.insert(count.item_id.get()) {
            return Err(CafeError::InvalidInput {
                field: "counts",
                message: format!("item {} appears more than once", count.item_id.get()),
            });
        }
    }

    Ok(())
}
