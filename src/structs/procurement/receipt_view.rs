//! A posted receipt as the contract presents it.

use crate::structs::ids::ItemId;

/// A posted receipt as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptView {
    /// The stable receipt key.
    pub key: String,
    /// The purchase order.
    pub po_id: i64,
    /// The outlet or store that received the goods.
    pub outlet_key: String,
    /// How many lines were posted.
    pub line_count: usize,
    /// The catalogue items that entered stock.
    pub received_items: Vec<ItemId>,
}
