//! The values needed to plan a production batch.

use crate::structs::ids::RecipeId;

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
