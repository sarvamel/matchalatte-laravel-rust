//! A batch as the contract presents it.

use crate::structs::enums::BatchStatus;
use crate::structs::ids::{BatchId, ItemId, RecipeId};

use super::batch_movement_view::BatchMovementView;

/// A batch as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchView {
    /// The batch identifier.
    pub id: BatchId,
    /// The stable batch key.
    pub key: String,
    /// The recipe version used.
    pub recipe_id: RecipeId,
    /// The item the batch produces.
    pub output_item_id: ItemId,
    /// The produced quantity in the recipe output unit.
    pub output_quantity: i64,
    /// The outlet that owns the batch.
    pub outlet_key: String,
    /// The current state.
    pub status: BatchStatus,
    /// The movements written by the completion.
    pub movements: Vec<BatchMovementView>,
}
