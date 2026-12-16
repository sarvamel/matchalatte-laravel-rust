//! Payment concerns: capturing payments, refunds, and money totals.

use lecibangkok_laravel::{Payment as CashierPayment, Refund};

use super::Orders;
use crate::engine::convert::{order_error, payment_method, payment_view, refund_view, totals_view};
use crate::structs::{CafeResult, NewPayment, NewRefund, OrderId, PaymentView, RefundView, TotalsView};

impl Orders {
    /// Captures a payment against a confirmed order.
    pub async fn pay(&self, order_id: OrderId, input: NewPayment) -> CafeResult<PaymentView> {
        let mut payment = CashierPayment::new(payment_method(input.method), input.amount, input.currency);

        payment.reference = input.reference;
        payment.idempotency_key = input.idempotency_key;

        self.cashier
            .pay(order_id.get(), payment)
            .await
            .map(payment_view)
            .map_err(order_error)
    }

    /// Refunds an order or part of it.
    pub async fn refund(&self, order_id: OrderId, input: NewRefund) -> CafeResult<RefundView> {
        let mut refund = Refund::new(input.reason);

        refund.lines = input.lines.map(|lines| lines.into_iter().map(Into::into).collect());
        refund.amount = input.amount;
        refund.method = input.method.map(payment_method);
        refund.payment_id = input.payment_id.map(Into::into);
        refund.idempotency_key = input.idempotency_key;

        self.cashier
            .refund(order_id.get(), refund)
            .await
            .map(refund_view)
            .map_err(order_error)
    }

    /// The current money totals of an order.
    pub async fn totals(&self, order_id: OrderId) -> CafeResult<TotalsView> {
        self.cashier
            .totals(order_id.get())
            .await
            .map(totals_view)
            .map_err(order_error)
    }
}
