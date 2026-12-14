use crate::structs::ids::ItemId;

/// One line of a new purchase order.
#[derive(Clone, Debug)]
pub struct NewPurchaseOrderLine {
    /// The catalogue item.
    pub item_id: ItemId,
    /// The ordered quantity in `unit`.
    pub quantity: i64,
    /// The unit the quantity is measured in.
    pub unit: String,
    /// The price per unit in minor units.
    pub unit_price: i64,
}

impl NewPurchaseOrderLine {
    /// A line for `quantity` units at `unit_price`.
    pub fn new(item_id: ItemId, quantity: i64, unit: impl Into<String>, unit_price: i64) -> Self {
        Self {
            item_id,
            quantity,
            unit: unit.into(),
            unit_price,
        }
    }
}
