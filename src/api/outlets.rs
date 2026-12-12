//! Outlet and shift types owned by the cafe contract.

use super::ids::ShiftId;

/// The state of a register shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShiftStatus {
    /// Open and taking orders.
    Open,
    /// Closed and reconciled.
    Closed,
}

impl ShiftStatus {
    pub(crate) fn from_dependency(status: jeruknipis_laravel::ShiftStatus) -> Self {
        match status {
            jeruknipis_laravel::ShiftStatus::Open => Self::Open,
            jeruknipis_laravel::ShiftStatus::Closed => Self::Closed,
        }
    }
}

/// A closed shift and its cash reconciliation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShiftSummaryView {
    /// The closed shift.
    pub shift_id: ShiftId,
    /// The state of the shift.
    pub status: ShiftStatus,
    /// The cash expected from the float and movements.
    pub expected_cash: i64,
    /// The cash counted at closing.
    pub counted_cash: i64,
    /// The counted cash minus the expected cash.
    pub difference: i64,
}
