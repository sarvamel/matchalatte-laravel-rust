//! Recipe management: creating and activating recipe versions.

use pisangambon_laravel::{NewRecipe as RecipeInput, Recipes};

use super::Kitchen;
use crate::engine::convert::{recipe_view, recipes_error};
use crate::structs::{CafeResult, NewRecipe, RecipeId, RecipeView};

impl Kitchen {
    /// Creates a recipe version from ingredient lines.
    pub async fn create_recipe(&self, input: NewRecipe) -> CafeResult<RecipeView> {
        let recipe = RecipeInput {
            key: input.key,
            name: input.name,
            product_item_id: input.product_item_id.get(),
            variant_id: None,
            output_item_id: input.product_item_id.get(),
            output_quantity: input.output_quantity,
            output_unit: input.output_unit,
            yield_bps: 10_000,
            effective_from: None,
            lines: input
                .lines
                .into_iter()
                .map(|line| pisangambon_laravel::NewRecipeLine {
                    item_id: line.item_id.get(),
                    quantity: line.quantity,
                    unit: line.unit,
                    waste_bps: 0,
                    stage: pisangambon_laravel::Stage::Final,
                    optional: false,
                })
                .collect(),
            modifier_effects: Vec::new(),
        };

        Recipes::new()
            .create_version(recipe)
            .await
            .map(recipe_view)
            .map_err(recipes_error)
    }

    /// Activates a recipe version so production can resolve it.
    pub async fn activate_recipe(&self, recipe_id: RecipeId) -> CafeResult<RecipeView> {
        Recipes::new()
            .activate(recipe_id.get())
            .await
            .map(recipe_view)
            .map_err(recipes_error)
    }
}
