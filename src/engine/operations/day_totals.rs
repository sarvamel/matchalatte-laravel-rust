//! Day totals read from the orders the shifts own.

use lecibangkok_laravel::{PaymentStatus, RefundStatus};

use super::Operations;
use crate::engine::convert::order_error;
use crate::structs::{CafeResult, ShiftId};

#[derive(Default)]
pub(super) struct DayTotals {
    pub(super) order_count: i64,
    pub(super) sales_total: i64,
    pub(super) payments_total: i64,
    pub(super) refund_total: i64,
    pub(super) expected_cash: i64,
}

impl Operations {
    /// Reads every order the shifts own, counting each shift once.
    pub(super) async fn day_totals(&self, shift_ids: &[ShiftId]) -> CafeResult<DayTotals> {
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
