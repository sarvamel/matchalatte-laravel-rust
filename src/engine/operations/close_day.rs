//! Closes one business day and records its totals.

use laravel::db::{self, Transaction};
use laravel::model::create;
use laravel::time::Timestamp;
use lecibangkok_laravel::{PaymentStatus, RefundStatus};

use super::{Operations, resolve};
use crate::engine::convert::{db_error, order_error};
use crate::models::DayClose;
use crate::structs::{CafeError, CafeResult, DayCloseView, NewDayClose, ShiftId};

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

        resolve(outcome).map(|row| day_close_view(&row))
    }
}

fn day_close_view(row: &DayClose) -> DayCloseView {
    DayCloseView {
        id: row.id,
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

#[derive(Default)]
struct DayTotals {
    order_count: i64,
    sales_total: i64,
    payments_total: i64,
    refund_total: i64,
    expected_cash: i64,
}

impl Operations {
    /// Reads every order the shifts own, counting each shift once.
    async fn day_totals(&self, shift_ids: &[ShiftId]) -> CafeResult<DayTotals> {
        let mut totals = DayTotals::default();
        let mut counted_shifts = std::collections::HashSet::with_capacity(shift_ids.len());

        for shift_id in shift_ids {
            if !counted_shifts.insert(shift_id.get()) {
                continue;
            }

            let orders = self
                .cashier
                .orders_for_shift(shift_id.get())
                .await
                .map_err(order_error)?;

            for order in orders {
                if matches!(
                    order.status,
                    lecibangkok_laravel::OrderStatus::Draft | lecibangkok_laravel::OrderStatus::Void
                ) {
                    continue;
                }

                totals.order_count += 1;
                totals.sales_total += order.grand_total;

                let payments = self.cashier.payments(order.id).await.map_err(order_error)?;
                let refunds = self.cashier.refunds(order.id).await.map_err(order_error)?;

                for payment in &payments {
                    if payment.status != PaymentStatus::Void {
                        totals.payments_total += payment.amount;
                    }
                    if payment.status == PaymentStatus::Captured
                        && payment.method == lecibangkok_laravel::PaymentMethod::Cash
                    {
                        totals.expected_cash += payment.amount;
                    }
                }

                for refund in &refunds {
                    if refund.status != RefundStatus::Done {
                        continue;
                    }

                    totals.refund_total += refund.amount;

                    let cash_refund = refund.payment_id.is_some_and(|payment_id| {
                        payments.iter().any(|payment| {
                            payment.id == payment_id && payment.method == lecibangkok_laravel::PaymentMethod::Cash
                        })
                    });

                    if cash_refund {
                        totals.expected_cash -= refund.amount;
                    }
                }
            }
        }

        Ok(totals)
    }
}
