//! Closes one business day and records its totals.

use laravel::db::{self, Transaction};
use laravel::model::create;
use laravel::time::Timestamp;

use super::{Operations, resolve};
use crate::engine::convert::db_error;
use crate::events::DayClosed;
use crate::models::DayClose;
use crate::structs::{CafeError, CafeResult, DayCloseId, DayCloseView, NewDayClose};

impl Operations {
    /// Closes one business day and records its totals.
    ///
    /// The order and payment totals come from the orders the shifts own. A
    /// close is idempotent by key; a second close for the same outlet and date
    /// under a different key is rejected.
    pub async fn close_day(&self, input: NewDayClose) -> CafeResult<DayCloseView> {
        if let Some(existing) = DayClose::query()
            .filter(DayClose::key.eq(input.key.as_str()))
            .first()
            .await
            .map_err(db_error)?
        {
            return Ok(day_close_view(&existing));
        }

        if input.business_date.len() != 10 {
            return Err(CafeError::InvalidInput {
                field: "business_date",
                message: "expected YYYY-MM-DD".to_owned(),
            });
        }

        let taken = DayClose::query()
            .filter(DayClose::outlet_key.eq(input.outlet_key.as_str()))
            .filter(DayClose::business_date.eq(input.business_date.as_str()))
            .exists()
            .await
            .map_err(db_error)?;

        if taken {
            return Err(CafeError::Conflict {
                message: format!("outlet `{}` already closed {}", input.outlet_key, input.business_date),
            });
        }

        let totals = self.day_totals(&input.shift_ids).await?;
        let closed_at: Timestamp = laravel::now().into();
        let difference = input.counted_cash - totals.expected_cash;
        let key = input.key.clone();

        let outcome: laravel::Result<DayClose> = db::transaction(async |_tx: &mut Transaction<'_>| {
            let row = create!(DayClose {
                key,
                outlet_key: input.outlet_key.clone(),
                business_date: input.business_date.clone(),
                order_count: totals.order_count,
                sales_total: totals.sales_total,
                payments_total: totals.payments_total,
                refund_total: totals.refund_total,
                expected_cash: totals.expected_cash,
                counted_cash: input.counted_cash,
                difference,
                status: "closed".to_owned(),
                closed_at,
                ..
            })
            .await?;

            Ok(row)
        })
        .await;

        let row = resolve(outcome)?;
        let view = day_close_view(&row);

        DayClosed {
            day_close: view.clone(),
        }
        .dispatch()
        .await
        .map_err(db_error)?;

        Ok(view)
    }
}

fn day_close_view(row: &DayClose) -> DayCloseView {
    DayCloseView {
        id: DayCloseId::new(row.id),
        key: row.key.clone(),
        outlet_key: row.outlet_key.clone(),
        business_date: row.business_date.clone(),
        order_count: row.order_count,
        sales_total: row.sales_total,
        payments_total: row.payments_total,
        refund_total: row.refund_total,
        expected_cash: row.expected_cash,
        counted_cash: row.counted_cash,
        difference: row.difference,
        closed_at: row.closed_at.to_string(),
    }
}
