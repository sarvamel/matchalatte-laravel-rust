use crate::structs::ids::{ItemId, PurchaseOrderId, PurchaseOrderLineId};

/// One purchase order line as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PurchaseOrderLineView {
    /// The line identifier.
    pub id: PurchaseOrderLineId,
    /// The purchase order the line belongs to.
    pub po_id: PurchaseOrderId,
    /// The catalogue item.
    pub item_id: ItemId,
    /// The ordered quantity in `unit`.
    pub quantity: i64,
    /// The unit the quantity is measured in.
    pub unit: String,
    /// The price per unit in minor units.
    pub unit_price: i64,
    /// The line total in minor units.
    pub line_total: i64,
    /// How much has been received so far.
    pub received_quantity: i64,
}
