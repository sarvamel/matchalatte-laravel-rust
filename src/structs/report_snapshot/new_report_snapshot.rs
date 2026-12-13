//! The values needed to write a report snapshot.

use laravel::time::Timestamp;

use crate::structs::enums::ReportKind;
use crate::structs::ids::ShiftId;

/// The values needed to write a report snapshot.
#[derive(Clone, Debug)]
pub struct NewReportSnapshot {
    /// The stable snapshot key.
    pub key: String,
    /// The report to write.
    pub report: ReportKind,
    /// The outlet the report covers, when narrowed to one.
    pub outlet_key: Option<String>,
    /// The first moment of the period.
    pub period_start: Timestamp,
    /// The last moment of the period.
    pub period_end: Timestamp,
    /// The shifts the report reads.
    pub shift_ids: Vec<ShiftId>,
}

impl NewReportSnapshot {
    /// A sales snapshot over `shift_ids`.
    pub fn sales(
        key: impl Into<String>,
        period_start: Timestamp,
        period_end: Timestamp,
        shift_ids: impl IntoIterator<Item = ShiftId>,
    ) -> Self {
        Self {
            key: key.into(),
            report: ReportKind::Sales,
            outlet_key: None,
            period_start,
            period_end,
            shift_ids: shift_ids.into_iter().collect(),
        }
    }

    /// Narrow the snapshot to one outlet.
    pub fn outlet(mut self, outlet_key: impl Into<String>) -> Self {
        self.outlet_key = Some(outlet_key.into());
        self
    }
}
