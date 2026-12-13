//! A refund to post against an order.

use crate::structs::enums::PaymentMethod;
use crate::structs::ids::{LineId, PaymentId};

/// A refund to post against an order.
#[derive(Clone, Debug)]
pub struct NewRefund {
    /// The lines to refund; `None` refunds every active line.
    pub lines: Option<Vec<LineId>>,
    /// The amount to give back; `None` uses the refunded lines' totals.
    pub amount: Option<i64>,
    /// How the money is returned; defaults to cash.
    pub method: Option<PaymentMethod>,
    /// Why the order was refunded.
    pub reason: String,
    /// The payment that is given back, when known.
    pub payment_id: Option<PaymentId>,
    /// A key that makes a retried refund idempotent.
    pub idempotency_key: Option<String>,
}

impl NewRefund {
    /// A full refund for `reason`.
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            lines: None,
            amount: None,
            method: None,
            reason: reason.into(),
            payment_id: None,
            idempotency_key: None,
        }
    }

    /// Refund only these lines.
    pub fn lines(mut self, lines: impl Into<Vec<LineId>>) -> Self {
        self.lines = Some(lines.into());
        self
    }

    /// Refund this amount.
    pub fn amount(mut self, amount: i64) -> Self {
        self.amount = Some(amount);
        self
    }

    /// Return the money through this method.
    pub fn method(mut self, method: PaymentMethod) -> Self {
        self.method = Some(method);
        self
    }

    /// Attach the payment that is given back.
    pub fn payment(mut self, payment_id: PaymentId) -> Self {
        self.payment_id = Some(payment_id);
        self
    }

    /// Attach an idempotency key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}
