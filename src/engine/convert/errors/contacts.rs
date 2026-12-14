//! Contact failures classified into the cafe error.

use crate::structs::CafeError;

pub(crate) fn contacts_error(error: salakbali_laravel::SalakError) -> CafeError {
    use salakbali_laravel::SalakError as E;

    let message = error.to_string();

    match &error {
        E::DuplicateEmail { .. } => CafeError::Conflict { message },
        E::InvalidName { .. } | E::InvalidEmail { .. } | E::TooLong { .. } => CafeError::InvalidInput {
            field: "contact",
            message,
        },
        _ => CafeError::Backend {
            operation: "contacts",
            message,
        },
    }
}
