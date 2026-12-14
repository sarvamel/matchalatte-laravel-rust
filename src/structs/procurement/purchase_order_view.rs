use super::purchase_order_line_view::PurchaseOrderLineView;
use crate::structs::enums::PurchaseOrderStatus;
use crate::structs::ids::{ContactId, PurchaseOrderId};

/// A purchase order as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PurchaseOrderView {
    /// The purchase order identifier.
    pub id: PurchaseOrderId,
    /// The stable purchase order key.
    pub key: String,
    /// The supplier contact.
    pub supplier_contact_id: ContactId,
    /// The outlet or store that receives the goods.
    pub outlet_key: String,
    /// The current state of the order.
    pub status: PurchaseOrderStatus,
    /// The three-letter currency code.
    pub currency: String,
    /// The ordered lines.
    pub lines: Vec<PurchaseOrderLineView>,
}
