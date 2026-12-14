use super::new_recipe_line::NewRecipeLine;
use crate::structs::ids::ItemId;

/// The values needed to create a recipe version.
#[derive(Clone, Debug)]
pub struct NewRecipe {
    /// The unique recipe key.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The product item the recipe belongs to.
    pub product_item_id: ItemId,
    /// How many output units one batch yields.
    pub output_quantity: i64,
    /// The unit of `output_quantity`.
    pub output_unit: String,
    /// The recipe lines.
    pub lines: Vec<NewRecipeLine>,
}

impl NewRecipe {
    /// A recipe that outputs its product item, with no lines yet.
    pub fn new(
        key: impl Into<String>,
        name: impl Into<String>,
        product_item_id: ItemId,
        output_quantity: i64,
        output_unit: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            product_item_id,
            output_quantity,
            output_unit: output_unit.into(),
            lines: Vec::new(),
        }
    }

    /// Add a consumed ingredient line.
    pub fn line(mut self, item_id: ItemId, quantity: i64, unit: impl Into<String>) -> Self {
        self.lines.push(NewRecipeLine::new(item_id, quantity, unit));
        self
    }
}
