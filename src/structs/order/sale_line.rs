//! A line on a sale request.

use crate::structs::ids::{ItemId, VariantId};

/// A line on a sale request.
#[derive(Clone, Debug)]
pub struct SaleLine {
    /// The catalogue item sold.
    pub item_id: ItemId,
    /// The chosen variant, when any.
    pub variant_id: Option<VariantId>,
    /// How many units are sold.
    pub quantity: i64,
}

impl SaleLine {
    /// `quantity` units of a catalogue item.
    pub fn new(item_id: ItemId, quantity: i64) -> Self {
        Self {
            item_id,
            variant_id: None,
            quantity,
        }
    }
}
