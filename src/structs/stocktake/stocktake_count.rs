//! One item counted in a stocktake.

use crate::structs::ids::ItemId;

/// One item counted in a stocktake.
#[derive(Clone, Debug)]
pub struct StocktakeCount {
    /// The counted catalogue item.
    pub item_id: ItemId,
    /// The quantity a person counted in the item's base unit.
    pub counted_quantity: i64,
}

impl StocktakeCount {
    /// A count of `counted_quantity` for `item_id`.
    pub fn new(item_id: ItemId, counted_quantity: i64) -> Self {
        Self {
            item_id,
            counted_quantity,
        }
    }
}
