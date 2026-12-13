//! The state of a production batch.

/// The state of a production batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BatchStatus {
    /// Planned but not started.
    Planned,
    /// Started and not completed.
    InProgress,
    /// Finished and posted to the ledger.
    Completed,
    /// Cancelled before completion.
    Cancelled,
}
