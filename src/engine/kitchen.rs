//! The kitchen surface: production batches driven by the kitchen package.

use manggagedong_laravel::{Kitchen as KitchenService, NewBatch as KitchenBatch};

use crate::engine::convert::{batch_view, kitchen_error};
use crate::structs::{BatchId, BatchView, CafeResult, NewBatch};

/// The kitchen use cases at the contract boundary.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kitchen;

impl Kitchen {
    /// A kitchen handle with no state.
    pub fn new() -> Self {
        Self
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
