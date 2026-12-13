//! A closed shift and its cash reconciliation.

use super::enums::ShiftStatus;
use super::ids::ShiftId;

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
