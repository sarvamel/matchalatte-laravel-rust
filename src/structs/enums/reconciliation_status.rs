//! The result of a reconciliation run.

/// The result of a reconciliation run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReconciliationStatus {
    /// Every compared value agreed.
    Balanced,
    /// At least one finding was reported.
    Findings,
}
