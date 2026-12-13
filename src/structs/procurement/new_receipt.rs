//! The values needed to receive a delivery.

use super::new_receipt_line::NewReceiptLine;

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
