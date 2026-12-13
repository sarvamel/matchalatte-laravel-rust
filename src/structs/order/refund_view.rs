//! A posted refund as the contract presents it.

use crate::structs::ids::{OrderId, RefundId};

/// A posted refund as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefundView {
    /// The refund identifier.
    pub id: RefundId,
    /// The order it refunds.
    pub order_id: OrderId,
    /// The amount in minor units.
    pub amount: i64,
    /// Why the order was refunded.
    pub reason: String,
}
