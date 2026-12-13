//! Cashier failures classified into the cafe error.

use crate::structs::CafeError;

pub(crate) fn order_error(error: lecibangkok_laravel::LeciError) -> CafeError {
    use lecibangkok_laravel::LeciError as E;

    let message = error.to_string();

    match &error {
        E::OrderNotFound(id) => CafeError::NotFound {
            entity: "order",
            id: *id,
        },
        E::LineNotFound(id) => CafeError::NotFound {
            entity: "order line",
            id: *id,
        },
        E::PaymentNotFound(id) => CafeError::NotFound {
            entity: "payment",
            id: *id,
        },
        E::ProductNotFound(id) => CafeError::NotFound {
            entity: "product",
            id: *id,
        },
        E::VariantNotFound(id) => CafeError::NotFound {
            entity: "variant",
            id: *id,
        },
        E::ModifierNotFound(id) => CafeError::NotFound {
            entity: "modifier",
            id: *id,
        },
        E::OutletNotFound(id) => CafeError::NotFound {
            entity: "outlet",
            id: *id,
        },
        E::RegisterNotFound(id) => CafeError::NotFound {
            entity: "register",
            id: *id,
        },
        E::ShiftNotFound(id) => CafeError::NotFound {
            entity: "shift",
            id: *id,
        },
        E::DuplicateKey { .. } => CafeError::Conflict { message },
        E::ShiftClosed(_) => CafeError::Conflict { message },
        E::InvalidStatus { .. }
        | E::EmptyOrder(_)
        | E::Overpayment { .. }
        | E::OverRefund { .. }
        | E::RegisterOutletMismatch { .. }
        | E::ShiftRegisterMismatch { .. }
        | E::MissingLedgerKey(_) => CafeError::Rejected { message },
        E::InvalidValue { .. }
        | E::InvalidQuantity(_)
        | E::InvalidAmount(_)
        | E::InvalidCurrency { .. }
        | E::CurrencyMismatch { .. }
        | E::ProductInactive(_) => CafeError::InvalidInput {
            field: "order",
            message,
        },
        E::MissingRecipe(_) | E::InsufficientStock { .. } => CafeError::Unavailable { message },
        _ => CafeError::Backend {
            operation: "orders",
            message,
        },
    }
}
