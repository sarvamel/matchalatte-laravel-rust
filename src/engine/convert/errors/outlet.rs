//! Outlet failures classified into the cafe error.

use crate::structs::CafeError;

pub(crate) fn outlet_error(error: jeruknipis_laravel::JerukError) -> CafeError {
    use jeruknipis_laravel::JerukError as E;

    let message = error.to_string();

    match &error {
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
        E::StaffNotFound(id) => CafeError::NotFound {
            entity: "staff contact",
            id: *id,
        },
        E::ShiftClosed(_) | E::ShiftAlreadyOpen(_) | E::DuplicateKey { .. } => CafeError::Conflict { message },
        E::RegisterOutletMismatch { .. } | E::NotStaff(_) => CafeError::Rejected { message },
        E::InvalidKey { .. }
        | E::InvalidName { .. }
        | E::InvalidTimezone { .. }
        | E::InvalidRate { .. }
        | E::InvalidAmount(_)
        | E::InvalidCurrency { .. } => CafeError::InvalidInput {
            field: "outlet",
            message,
        },
        _ => CafeError::Backend {
            operation: "outlets",
            message,
        },
    }
}
