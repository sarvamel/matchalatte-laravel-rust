//! Kitchen failures classified into the cafe error.

use crate::structs::CafeError;

pub(crate) fn kitchen_error(error: manggagedong_laravel::ManggaError) -> CafeError {
    use manggagedong_laravel::ManggaError as E;

    let message = error.to_string();

    match &error {
        E::BatchNotFound(id) => CafeError::NotFound {
            entity: "batch",
            id: *id,
        },
        E::FulfillmentNotFound(id) => CafeError::NotFound {
            entity: "fulfillment",
            id: *id,
        },
        E::WasteNotFound(id) => CafeError::NotFound {
            entity: "waste",
            id: *id,
        },
        E::ItemNotFound(id) => CafeError::NotFound {
            entity: "item",
            id: *id,
        },
        E::RecipeNotFound(id) => CafeError::NotFound {
            entity: "recipe",
            id: *id,
        },
        E::DuplicateKey { .. } => CafeError::Conflict { message },
        E::InvalidBatchStatus { .. } | E::OutputUnitMismatch { .. } | E::MissingLedgerKey(_) => {
            CafeError::Rejected { message }
        }
        E::InvalidKey { .. } | E::InvalidOutlet { .. } | E::InvalidQuantity(_) | E::InvalidExplosion => {
            CafeError::InvalidInput {
                field: "batch",
                message,
            }
        }
        _ => CafeError::Backend {
            operation: "kitchen",
            message,
        },
    }
}
