//! Procurement types owned by the cafe contract.

use super::ids::ItemId;

/// One delivered line on a receipt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewReceiptLine {
    /// The purchase order line.
    pub po_line_id: i64,
    /// The delivered quantity in `unit`.
    pub quantity: i64,
    /// The unit the delivered quantity is measured in.
    pub unit: String,
    /// The accepted quantity in the item's base unit.
    pub accepted_quantity: i64,
    /// The rejected quantity in the item's base unit.
    pub rejected_quantity: i64,
    /// The cost per base unit in minor units.
    pub unit_cost: i64,
}

impl NewReceiptLine {
    /// A delivered line with accepted and rejected base quantities.
    pub fn new(
        po_line_id: i64,
        quantity: i64,
        unit: impl Into<String>,
        accepted_quantity: i64,
        rejected_quantity: i64,
        unit_cost: i64,
    ) -> Self {
        Self {
            po_line_id,
            quantity,
            unit: unit.into(),
            accepted_quantity,
            rejected_quantity,
            unit_cost,
        }
    }
}

/// The values needed to receive a delivery.
#[derive(Clone, Debug)]
pub struct NewReceipt {
    /// The stable receipt key.
    pub key: String,
    /// The purchase order.
    pub po_id: i64,
    /// The outlet or store that received the goods.
    pub outlet_key: String,
    /// Free-form notes.
    pub notes: Option<String>,
    /// The delivered lines.
    pub lines: Vec<NewReceiptLine>,
}

impl NewReceipt {
    /// A delivery with no lines.
    pub fn new(key: impl Into<String>, po_id: i64, outlet_key: impl Into<String>, lines: Vec<NewReceiptLine>) -> Self {
        Self {
            key: key.into(),
            po_id,
            outlet_key: outlet_key.into(),
            notes: None,
            lines,
        }
    }

    /// Attach free-form notes.
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }
}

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
