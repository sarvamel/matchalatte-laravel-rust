//! Procurement failures classified into the cafe error.

use crate::structs::CafeError;

pub(crate) fn procurement_error(error: sirsakratu_laravel::SirsakError) -> CafeError {
    use sirsakratu_laravel::SirsakError as E;

    let message = error.to_string();

    match &error {
        E::ContactNotFound(id) => CafeError::NotFound {
            entity: "supplier",
            id: *id,
        },
        E::ItemNotFound(id) => CafeError::NotFound {
            entity: "item",
            id: *id,
        },
        E::PurchaseOrderNotFound(id) => CafeError::NotFound {
            entity: "purchase order",
            id: *id,
        },
        E::PurchaseOrderLineNotFound(id) => CafeError::NotFound {
            entity: "purchase order line",
            id: *id,
        },
        E::DuplicateKey { .. } => CafeError::Conflict { message },
        E::InvalidPurchaseOrderStatus { .. } | E::OverReceive { .. } | E::LineNotInOrder { .. } => {
            CafeError::Rejected { message }
        }
        E::InvalidKey { .. }
        | E::InvalidQuantity(_)
        | E::InvalidAmount(_)
        | E::InvalidCurrency { .. }
        | E::NotSupplier(_)
        | E::EmptyPurchaseOrder { .. }
        | E::MissingLedgerKey(_) => CafeError::InvalidInput {
            field: "receipt",
            message,
        },
        _ => CafeError::Backend {
            operation: "procurement",
            message,
        },
    }
}
