//! Cashier failures classified into the cafe error.

use nanasmuda_laravel::CouponError;

use super::{db_error, kitchen_error, ledger_error, loyalty_error, outlet_error, recipes_error};
use crate::structs::CafeError;

pub(crate) fn order_error(error: lecibangkok_laravel::LeciError) -> CafeError {
    use lecibangkok_laravel::LeciError as E;

    let message = error.to_string();

    match error {
        E::OrderNotFound(id) => CafeError::NotFound { entity: "order", id },
        E::LineNotFound(id) => CafeError::NotFound {
            entity: "order line",
            id,
        },
        E::PaymentNotFound(id) => CafeError::NotFound { entity: "payment", id },
        E::ProductNotFound(id) => CafeError::NotFound { entity: "product", id },
        E::VariantNotFound(id) => CafeError::NotFound { entity: "variant", id },
        E::ModifierNotFound(id) => CafeError::NotFound { entity: "modifier", id },
        E::OutletNotFound(id) => CafeError::NotFound { entity: "outlet", id },
        E::RegisterNotFound(id) => CafeError::NotFound { entity: "register", id },
        E::ShiftNotFound(id) => CafeError::NotFound { entity: "shift", id },
        E::DuplicateKey { .. } | E::ShiftClosed(_) => CafeError::Conflict { message },
        E::InvalidStatus { .. }
        | E::EmptyOrder(_)
        | E::Overpayment { .. }
        | E::OverRefund { .. }
        | E::RegisterOutletMismatch { .. }
        | E::ShiftRegisterMismatch { .. }
        | E::ProductInactive(_) => CafeError::Rejected { message },
        E::MissingLedgerKey(_) | E::MissingRecipe(_) | E::InsufficientStock { .. } => {
            CafeError::Unavailable { message }
        }
        E::InvalidValue { .. } => CafeError::InvalidInput {
            field: "value",
            message,
        },
        E::InvalidQuantity(_) => CafeError::InvalidInput {
            field: "quantity",
            message,
        },
        E::InvalidAmount(_) => CafeError::InvalidInput {
            field: "amount",
            message,
        },
        E::InvalidCurrency { .. } | E::CurrencyMismatch { .. } => CafeError::InvalidInput {
            field: "currency",
            message,
        },
        E::Coupon(inner) => coupon_error(inner),
        E::Money { .. } => CafeError::InvalidInput {
            field: "amount",
            message,
        },
        // The unit package is transitive here, so its error type cannot be
        // named; every unit failure on this path is an input-side rejection.
        E::Unit(_) => CafeError::InvalidInput { field: "unit", message },
        E::Ledger(inner) => ledger_error(inner),
        E::Kitchen(inner) => kitchen_error(inner),
        E::Recipe(inner) => recipes_error(inner),
        E::Loyalty(inner) => loyalty_error(inner),
        E::Outlet(inner) => outlet_error(inner),
        E::Database(inner) => db_error(inner),
    }
}

fn coupon_error(error: CouponError) -> CafeError {
    use CouponError as E;

    let message = error.to_string();

    match error {
        E::InvalidCode => CafeError::InvalidInput { field: "code", message },
        E::AlreadyExists(_) | E::UsageLimitReached(_) | E::PerUserLimitReached(..) | E::AlreadyRevoked(_) => {
            CafeError::Conflict { message }
        }
        // The coupon is keyed by code string, so there is no numeric id for
        // the NotFound variant; the code goes in the message.
        E::NotFound(_) => CafeError::InvalidInput {
            field: "coupon",
            message,
        },
        E::Inactive(_)
        | E::NotStarted(..)
        | E::Expired(..)
        | E::MinSubtotal(..)
        | E::RedeemerRequired(_)
        | E::CurrencyMismatch(..)
        | E::MissingCurrency(_) => CafeError::Rejected { message },
        E::NegativeAmount(_) => CafeError::InvalidInput {
            field: "amount",
            message,
        },
        E::EmptyCurrency => CafeError::InvalidInput {
            field: "currency",
            message,
        },
        E::InvalidPercent(_) => CafeError::InvalidInput {
            field: "percent",
            message,
        },
        E::InvalidValue(_) => CafeError::InvalidInput {
            field: "value",
            message,
        },
        E::InvalidWindow => CafeError::InvalidInput {
            field: "window",
            message,
        },
        E::InvalidRedeemer => CafeError::InvalidInput {
            field: "redeemer",
            message,
        },
        E::RedemptionNotFound(id) => CafeError::NotFound {
            entity: "coupon redemption",
            id,
        },
        E::Database(inner) => db_error(inner),
    }
}
