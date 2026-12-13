//! One line as the contract presents it.

use crate::structs::ids::{ItemId, LineId, OrderId, VariantId};

/// One line as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineView {
    /// The line identifier.
    pub id: LineId,
    /// The order that owns it.
    pub order_id: OrderId,
    /// The catalogue item sold.
    pub item_id: ItemId,
    /// The chosen variant, when any.
    pub variant_id: Option<VariantId>,
    /// How many units were sold.
    pub quantity: i64,
    /// The base price per unit in minor units.
    pub unit_price: i64,
    /// The amount the line contributes to the grand total.
    pub line_total: i64,
}
