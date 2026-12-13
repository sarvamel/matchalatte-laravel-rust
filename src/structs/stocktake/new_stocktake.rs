//! The values needed to open a stocktake session.

use crate::structs::ids::ItemId;

use super::stocktake_count::StocktakeCount;

/// The values needed to open a stocktake session.
#[derive(Clone, Debug)]
pub struct NewStocktake {
    /// The stable session key.
    pub key: String,
    /// The outlet being counted.
    pub outlet_key: String,
    /// The counted items.
    pub counts: Vec<StocktakeCount>,
}

impl NewStocktake {
    /// A session at `outlet_key` with no counts yet.
    pub fn new(key: impl Into<String>, outlet_key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            outlet_key: outlet_key.into(),
            counts: Vec::new(),
        }
    }

    /// Count `counted_quantity` of `item_id`.
    pub fn count(mut self, item_id: ItemId, counted_quantity: i64) -> Self {
        self.counts.push(StocktakeCount::new(item_id, counted_quantity));
        self
    }
}
