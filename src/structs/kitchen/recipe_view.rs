use crate::structs::ids::{ItemId, RecipeId};

/// A recipe version as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeView {
    /// The recipe identifier.
    pub id: RecipeId,
    /// The unique recipe key.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The product item this recipe produces.
    pub product_item_id: ItemId,
    /// The item the recipe produces, usually the product item.
    pub output_item_id: ItemId,
    /// How many output units one batch yields.
    pub output_quantity: i64,
    /// The unit of `output_quantity`.
    pub output_unit: String,
    /// Whether the version can be resolved.
    pub active: bool,
}
