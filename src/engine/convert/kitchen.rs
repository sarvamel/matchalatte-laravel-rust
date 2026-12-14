//! Batch records and their contract view.

use crate::structs::{BatchMovementView, BatchStatus, BatchView};

fn batch_status(value: manggagedong_laravel::BatchStatus) -> BatchStatus {
    match value {
        manggagedong_laravel::BatchStatus::Planned => BatchStatus::Planned,
        manggagedong_laravel::BatchStatus::InProgress => BatchStatus::InProgress,
        manggagedong_laravel::BatchStatus::Completed => BatchStatus::Completed,
        manggagedong_laravel::BatchStatus::Cancelled => BatchStatus::Cancelled,
    }
}

pub(crate) fn batch_view(result: manggagedong_laravel::BatchResult) -> BatchView {
    BatchView {
        id: result.batch.id.into(),
        key: result.batch.key,
        recipe_id: result.batch.recipe_id.into(),
        output_item_id: result.batch.output_item_id.into(),
        output_quantity: result.batch.output_quantity,
        outlet_key: result.batch.outlet_key,
        status: batch_status(result.batch.status),
        movements: result
            .movements
            .into_iter()
            .map(|movement| BatchMovementView {
                item_id: movement.item_id.into(),
                quantity: movement.quantity,
                consumed: movement.kind == manggagedong_laravel::BatchMovementKind::PrepOut,
            })
            .collect(),
    }
}

pub(crate) fn recipe_view(recipe: pisangambon_laravel::Recipe) -> crate::structs::RecipeView {
    crate::structs::RecipeView {
        id: recipe.id.into(),
        key: recipe.key,
        name: recipe.name,
        product_item_id: recipe.product_item_id.into(),
        output_item_id: recipe.output_item_id.into(),
        output_quantity: recipe.output_quantity,
        output_unit: recipe.output_unit,
        active: recipe.active,
    }
}
