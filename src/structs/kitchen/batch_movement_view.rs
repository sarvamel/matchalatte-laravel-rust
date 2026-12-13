//! One ledger movement written by a batch completion.

use crate::structs::ids::ItemId;

/// One ledger movement written by a batch completion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchMovementView {
    /// The catalogue item moved.
    pub item_id: ItemId,
    /// The signed quantity in the item's base unit.
    pub quantity: i64,
    /// Whether the movement added or consumed material.
    pub consumed: bool,
}
