//! A payment to capture against a confirmed order.

use crate::structs::enums::PaymentMethod;

/// A payment to capture against a confirmed order.
#[derive(Clone, Debug)]
pub struct NewPayment {
    /// How the customer paid.
    pub method: PaymentMethod,
    /// The amount in minor units.
    pub amount: i64,
    /// The three-letter currency code.
    pub currency: String,
    /// An external reference.
    pub reference: Option<String>,
    /// A key that makes a retried payment idempotent.
    pub idempotency_key: Option<String>,
}

impl NewPayment {
    /// A payment of `amount` in `currency`.
    pub fn new(method: PaymentMethod, amount: i64, currency: impl Into<String>) -> Self {
        Self {
            method,
            amount,
            currency: currency.into(),
            reference: None,
            idempotency_key: None,
        }
    }

    /// Attach an external reference.
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    /// Attach an idempotency key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}
