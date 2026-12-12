//! Errors surfaced by the cafe public contract.
//!
//! The variants are the cafe's own. A failure inside a lower package is mapped
//! to one of these variants at the boundary; no dependency error type appears
//! in this enum or in a public signature.

/// A `Result` whose error is [`CafeError`].
pub type CafeResult<T> = Result<T, CafeError>;

/// Why a cafe use case did not succeed.
#[derive(Clone, Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CafeError {
    /// A configuration value is not one of the accepted values.
    #[error("invalid `{name}` value `{value}`")]
    InvalidConfig {
        /// The configuration key.
        name: &'static str,
        /// The rejected value.
        value: String,
    },
    /// An input value was rejected.
    #[error("invalid `{field}`: {message}")]
    InvalidInput {
        /// The input field.
        field: &'static str,
        /// Why the value was rejected.
        message: String,
    },
    /// The requested record does not exist.
    #[error("{entity} {id} does not exist")]
    NotFound {
        /// The record kind.
        entity: &'static str,
        /// The requested identifier.
        id: i64,
    },
    /// The request conflicts with existing state.
    #[error("conflict: {message}")]
    Conflict {
        /// Why the request conflicts.
        message: String,
    },
    /// The requested transition or quantity is not allowed.
    #[error("rejected: {message}")]
    Rejected {
        /// Why the request was rejected.
        message: String,
    },
    /// A resource the use case needs is not available.
    #[error("unavailable: {message}")]
    Unavailable {
        /// What is missing or exhausted.
        message: String,
    },
    /// A lower package failed for a reason the cafe does not classify.
    #[error("backend failure in {operation}: {message}")]
    Backend {
        /// The use case area that failed.
        operation: &'static str,
        /// The failure as reported by the lower package.
        message: String,
    },
}
