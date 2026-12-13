//! A captured payment as the contract presents it.

use crate::structs::enums::PaymentMethod;
use crate::structs::ids::{OrderId, PaymentId};

/// A captured payment as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaymentView {
    /// The payment identifier.
    pub id: PaymentId,
    /// The order it pays.
    pub order_id: OrderId,
    /// How the customer paid.
    pub method: PaymentMethod,
    /// The amount in minor units.
    pub amount: i64,
    /// The three-letter currency code.
    pub currency: String,
    /// An external reference.
    pub reference: Option<String>,
}
