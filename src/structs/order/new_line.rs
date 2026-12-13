//! A line to add to a draft order.

use crate::structs::ids::{ItemId, ModifierId, VariantId};

/// A line to add to a draft order.
#[derive(Clone, Debug)]
pub struct NewLine {
    /// The catalogue item sold.
    pub item_id: ItemId,
    /// The chosen variant, when any.
    pub variant_id: Option<VariantId>,
    /// How many units are sold.
    pub quantity: i64,
    /// The selected modifiers.
    pub modifier_ids: Vec<ModifierId>,
    /// Free-form notes.
    pub notes: Option<String>,
}

impl NewLine {
    /// `quantity` units of a catalogue item.
    pub fn new(item_id: ItemId, quantity: i64) -> Self {
        Self {
            item_id,
            variant_id: None,
            quantity,
            modifier_ids: Vec::new(),
            notes: None,
        }
    }

    /// Sell a specific variant.
    pub fn variant(mut self, variant_id: VariantId) -> Self {
        self.variant_id = Some(variant_id);
        self
    }

    /// Attach a modifier.
    pub fn modifier(mut self, modifier_id: ModifierId) -> Self {
        self.modifier_ids.push(modifier_id);
        self
    }

    /// Attach free-form notes.
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }
}
