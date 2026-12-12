use laravel::model::model;
use laravel::time::Timestamp;

/// One reconciliation run over a period.
#[model(table = "matchalatte_reconciliations")]
pub struct Reconciliation {
    /// The primary key.
    pub id: i64,
    /// The stable run key.
    pub key: String,
    /// The outlet the run covers.
    pub outlet_key: String,
    /// The first moment of the period.
    pub period_start: Timestamp,
    /// The last moment of the period.
    pub period_end: Timestamp,
    /// The packages the run compared.
    pub sources: String,
    /// How many findings the run reported.
    pub finding_count: i64,
    /// The run result: `balanced` or `findings`.
    pub status: String,
    /// When the row was created.
    pub created_at: Timestamp,
    /// When the row was last updated.
    pub updated_at: Timestamp,
}
