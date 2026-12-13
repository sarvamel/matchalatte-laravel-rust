//! The state of a register shift.

/// The state of a register shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShiftStatus {
    /// Open and taking orders.
    Open,
    /// Closed and reconciled.
    Closed,
}

impl ShiftStatus {
    /// Maps the lower package shift state onto the cafe state.
    pub(crate) fn from_dependency(status: jeruknipis_laravel::ShiftStatus) -> Self {
        match status {
            jeruknipis_laravel::ShiftStatus::Open => Self::Open,
            jeruknipis_laravel::ShiftStatus::Closed => Self::Closed,
        }
    }
}
