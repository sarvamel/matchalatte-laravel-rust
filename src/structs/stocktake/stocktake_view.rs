//! A stocktake session as the contract presents it.

use crate::structs::enums::StocktakeStatus;
use crate::structs::ids::StocktakeId;

use super::stocktake_line_view::StocktakeLineView;

/// A stocktake session as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StocktakeView {
    /// The session identifier.
    pub id: StocktakeId,
    /// The stable session key.
    pub key: String,
    /// The outlet being counted.
    pub outlet_key: String,
    /// The session state.
    pub status: StocktakeStatus,
    /// The counted items.
    pub lines: Vec<StocktakeLineView>,
}
