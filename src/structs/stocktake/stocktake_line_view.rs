//! One counted item as the contract presents it.

use crate::structs::ids::{ItemId, StocktakeLineId};

/// One counted item as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StocktakeLineView {
    /// The line identifier.
    pub id: StocktakeLineId,
    /// The counted catalogue item.
    pub item_id: ItemId,
    /// The quantity the ledger reported when the session opened.
    pub expected_quantity: i64,
    /// The quantity a person counted.
    pub counted_quantity: i64,
    /// The counted quantity minus the expected quantity.
    pub difference: i64,
}
