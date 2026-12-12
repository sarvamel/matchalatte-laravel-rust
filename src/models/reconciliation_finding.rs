use laravel::model::model;
use laravel::time::Timestamp;

/// One disagreement recorded by a reconciliation run.
#[model(table = "matchalatte_reconciliation_findings")]
pub struct ReconciliationFinding {
    /// The primary key.
    pub id: i64,
    /// The run that reported the finding.
    pub reconciliation_id: i64,
    /// What disagreed.
    pub kind: String,
    /// The owner record the finding points at.
    pub reference: String,
    /// When the row was created.
    pub created_at: Timestamp,
    /// When the row was last updated.
    pub updated_at: Timestamp,
}
