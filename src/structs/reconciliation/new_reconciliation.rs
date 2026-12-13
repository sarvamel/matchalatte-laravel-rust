//! The values needed to reconcile a period.

use laravel::time::Timestamp;

use crate::structs::ids::ShiftId;

/// The values needed to reconcile a period.
#[derive(Clone, Debug)]
pub struct NewReconciliation {
    /// The stable run key.
    pub key: String,
    /// The outlet the run covers.
    pub outlet_key: String,
    /// The first moment of the period.
    pub period_start: Timestamp,
    /// The last moment of the period.
    pub period_end: Timestamp,
    /// The shifts the run compares.
    pub shift_ids: Vec<ShiftId>,
}

impl NewReconciliation {
    /// A run over `shift_ids` between `period_start` and `period_end`.
    pub fn new(
        key: impl Into<String>,
        outlet_key: impl Into<String>,
        period_start: Timestamp,
        period_end: Timestamp,
        shift_ids: impl IntoIterator<Item = ShiftId>,
    ) -> Self {
        Self {
            key: key.into(),
            outlet_key: outlet_key.into(),
            period_start,
            period_end,
            shift_ids: shift_ids.into_iter().collect(),
        }
    }
}
