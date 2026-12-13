//! Ledger failures classified into the cafe error.

use crate::structs::CafeError;

pub(crate) fn ledger_error(error: jambubiji_laravel::LedgerError) -> CafeError {
    use jambubiji_laravel::LedgerError as E;

    let message = error.to_string();

    match &error {
        E::ClaimNotFound(id) => CafeError::NotFound {
            entity: "stock claim",
            id: *id,
        },
        E::MovementNotFound(id) => CafeError::NotFound {
            entity: "stock movement",
            id: *id,
        },
        E::ClaimClosed(..) | E::ClaimOverConsumed(..) | E::ClaimOverReleased(..) | E::KeyConflict(..) => {
            CafeError::Conflict { message }
        }
        E::BalanceNotFound(..) | E::InsufficientBalance { .. } => CafeError::Unavailable { message },
        E::InvalidItem
        | E::InvalidLocation
        | E::InvalidKind
        | E::InvalidQuantity(_)
        | E::InvalidInterval
        | E::SameLocation(_) => CafeError::InvalidInput {
            field: "ledger",
            message,
        },
        E::InvalidOwner | E::InvalidReference | E::InvalidKey => CafeError::Rejected { message },
        _ => CafeError::Backend {
            operation: "ledger",
            message,
        },
    }
}
