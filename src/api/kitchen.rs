//! Kitchen, batch, and recipe types owned by the cafe contract.

use super::ids::{BatchId, ItemId, RecipeId};

/// The state of a production batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BatchStatus {
    /// Planned but not started.
    Planned,
    /// Started and not completed.
    InProgress,
    /// Finished and posted to the ledger.
    Completed,
    /// Cancelled before completion.
    Cancelled,
}

/// The values needed to plan a production batch.
#[derive(Clone, Debug)]
pub struct NewBatch {
    /// The stable batch key.
    pub key: String,
    /// The recipe version to use.
    pub recipe_id: RecipeId,
    /// The produced quantity in the recipe output unit.
    pub output_quantity: i64,
    /// The outlet that owns the batch.
    pub outlet_key: String,
    /// An external reference.
    pub reference: Option<String>,
}

impl NewBatch {
    /// A batch for `output_quantity` recipe outputs.
    pub fn new(
        key: impl Into<String>,
        recipe_id: RecipeId,
        output_quantity: i64,
        outlet_key: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            recipe_id,
            output_quantity,
            outlet_key: outlet_key.into(),
            reference: None,
        }
    }

    /// Attach an external reference.
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }
}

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
