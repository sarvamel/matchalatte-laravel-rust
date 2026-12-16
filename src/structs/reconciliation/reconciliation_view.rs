//! A reconciliation run as the contract presents it.

use crate::structs::enums::ReconciliationStatus;
use crate::structs::ids::ReconciliationId;

use super::reconciliation_finding_view::ReconciliationFindingView;

/// A reconciliation run as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconciliationView {
    /// The run identifier.
    pub id: ReconciliationId,
    /// The stable run key.
    pub key: String,
    /// The outlet the run covers.
    pub outlet_key: String,
    /// The run result.
    pub status: ReconciliationStatus,
    /// How many findings the run reported.
    pub finding_count: i64,
    /// The findings themselves.
    pub findings: Vec<ReconciliationFindingView>,
}
