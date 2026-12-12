//! Loyalty types owned by the cafe contract.

/// The result of running point expiration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpiredPointsView {
    /// How many earn entries expired.
    pub expired_entries: usize,
}
