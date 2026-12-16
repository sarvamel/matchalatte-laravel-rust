//! A written report snapshot.

use crate::structs::enums::ReportKind;
use crate::structs::ids::ReportSnapshotId;

/// A written report snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportSnapshotView {
    /// The snapshot identifier.
    pub id: ReportSnapshotId,
    /// The stable snapshot key.
    pub key: String,
    /// The report name.
    pub report: ReportKind,
    /// The outlet the report covers, when narrowed to one.
    pub outlet_key: Option<String>,
    /// How many orders the report counted.
    pub order_count: i64,
    /// The sum of the grand totals.
    pub grand_total: i64,
    /// The sum of the captured payments.
    pub paid_total: i64,
    /// The sum of the change returned.
    pub change_total: i64,
    /// When the snapshot was written, in RFC 3339.
    pub created_at: String,
}
