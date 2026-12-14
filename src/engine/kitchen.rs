//! The kitchen surface: production batches driven by the kitchen package.

use manggagedong_laravel::{Kitchen as KitchenService, NewBatch as KitchenBatch};

use pisangambon_laravel::{NewRecipe as RecipeInput, Recipes};

use crate::engine::convert::{batch_view, kitchen_error, recipe_view, recipes_error};
use crate::structs::{BatchId, BatchView, CafeResult, NewBatch, NewRecipe, RecipeId, RecipeView};

/// The kitchen use cases at the contract boundary.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kitchen;

impl Kitchen {
    /// A kitchen handle with no state.
    pub fn new() -> Self {
        Self
    }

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

    /// Plans, starts, and completes a batch, returning its ledger movements.
    pub async fn produce(&self, input: NewBatch) -> CafeResult<BatchView> {
        let service = KitchenService::new();
        let mut batch = KitchenBatch::new(
            input.key,
            input.recipe_id.get(),
            input.output_quantity,
            input.outlet_key,
        );

        batch.reference = input.reference;

        let planned = service.plan(batch).await.map_err(kitchen_error)?;
        service.start(planned.id).await.map_err(kitchen_error)?;

        let key = format!("matchalatte:batch:{}:complete", planned.key);

        service
            .complete(planned.id, &key)
            .await
            .map(batch_view)
            .map_err(kitchen_error)
    }

    /// Completes an existing in-progress batch.
    pub async fn complete(&self, batch_id: BatchId, idempotency_key: &str) -> CafeResult<BatchView> {
        KitchenService::new()
            .complete(batch_id.get(), idempotency_key)
            .await
            .map(batch_view)
            .map_err(kitchen_error)
    }
}
