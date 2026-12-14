use super::new_purchase_order_line::NewPurchaseOrderLine;
use crate::structs::ids::ContactId;

/// The values needed to create a purchase order.
#[derive(Clone, Debug)]
pub struct NewPurchaseOrder {
    /// The stable purchase order key.
    pub key: String,
    /// The supplier contact.
    pub supplier_contact_id: ContactId,
    /// The outlet or store that receives the goods.
    pub outlet_key: String,
    /// The three-letter currency code.
    pub currency: String,
    /// The ordered lines.
    pub lines: Vec<NewPurchaseOrderLine>,
}

impl NewPurchaseOrder {
    /// A purchase order with no lines yet.
    pub fn new(
        key: impl Into<String>,
        supplier_contact_id: ContactId,
        outlet_key: impl Into<String>,
        currency: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            supplier_contact_id,
            outlet_key: outlet_key.into(),
            currency: currency.into(),
            lines: Vec::new(),
        }
    }

    /// Add a line.
    pub fn line(mut self, line: NewPurchaseOrderLine) -> Self {
        self.lines.push(line);
        self
    }
}
