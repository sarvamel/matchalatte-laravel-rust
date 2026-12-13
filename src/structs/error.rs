//! The result alias surfaced by the cafe public contract.

use super::enums::CafeError;

/// A `Result` whose error is [`CafeError`].
pub type CafeResult<T> = Result<T, CafeError>;
