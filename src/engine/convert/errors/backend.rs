//! Failures that the cafe does not classify, mapped to one backend variant.

use crate::structs::CafeError;

pub(crate) fn loyalty_error(error: markisaungu_laravel::MarkisaError) -> CafeError {
    CafeError::Backend {
        operation: "loyalty",
        message: error.to_string(),
    }
}

pub(crate) fn catalog_error(error: nanasmadu_laravel::NanasError) -> CafeError {
    CafeError::Backend {
        operation: "catalog",
        message: error.to_string(),
    }
}

pub(crate) fn db_error(error: laravel::Error) -> CafeError {
    CafeError::Backend {
        operation: "database",
        message: error.to_string(),
    }
}
