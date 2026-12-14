//! Recipe failures classified into the cafe error.

use crate::structs::CafeError;

pub(crate) fn recipes_error(error: pisangambon_laravel::PisangError) -> CafeError {
    use pisangambon_laravel::PisangError as E;

    let message = error.to_string();

    match &error {
        E::DuplicateKey { .. } => CafeError::Conflict { message },
        E::InvalidKey { .. }
        | E::InvalidName { .. }
        | E::InvalidOutputQuantity { .. }
        | E::InvalidYield(_)
        | E::InvalidWaste(_)
        | E::InvalidLineQuantity { .. } => CafeError::InvalidInput {
            field: "recipe",
            message,
        },
        _ => CafeError::Backend {
            operation: "recipes",
            message,
        },
    }
}
