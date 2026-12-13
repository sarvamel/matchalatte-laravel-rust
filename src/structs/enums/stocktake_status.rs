//! The state of a stocktake session.

/// The state of a stocktake session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StocktakeStatus {
    /// Counting is in progress.
    Open,
    /// Counts are posted and the session is final.
    Closed,
}
