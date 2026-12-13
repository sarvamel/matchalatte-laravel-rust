//! The order as the contract presents it.

use crate::structs::enums::{Channel, OrderStatus};
use crate::structs::ids::{OrderId, OutletId, RegisterId, ShiftId};

/// The order as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderView {
    /// The order identifier.
    pub id: OrderId,
    /// The stable order key.
    pub key: String,
    /// The outlet that sells it.
    pub outlet_id: OutletId,
    /// The register that opened it.
    pub register_id: RegisterId,
    /// The shift that owns it.
    pub shift_id: ShiftId,
    /// The current state.
    pub status: OrderStatus,
    /// Where it is served.
    pub channel: Channel,
    /// The three-letter currency code.
    pub currency: String,
    /// The sum of line subtotals.
    pub subtotal: i64,
    /// The total discount.
    pub discount_total: i64,
    /// The total service charge.
    pub service_total: i64,
    /// The total tax.
    pub tax_total: i64,
    /// The rounding adjustment.
    pub rounding_total: i64,
    /// The amount the customer owes.
    pub grand_total: i64,
    /// The sum of captured payments.
    pub paid_total: i64,
    /// The change returned to the customer.
    pub change_total: i64,
}
