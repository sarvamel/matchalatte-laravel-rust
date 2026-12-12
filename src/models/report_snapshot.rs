use laravel::model::model;
use laravel::time::Timestamp;

/// One immutable aggregate written for a report.
#[model(table = "matchalatte_report_snapshots")]
pub struct ReportSnapshot {
    /// The primary key.
    pub id: i64,
    /// The stable snapshot key.
    pub key: String,
    /// The report name.
    pub report: String,
    /// The outlet the report covers, when it is narrowed to one.
    pub outlet_key: Option<String>,
    /// The first moment of the period.
    pub period_start: Timestamp,
    /// The last moment of the period.
    pub period_end: Timestamp,
    /// How many orders the report counted.
    pub order_count: i64,
    /// The sum of the grand totals.
    pub grand_total: i64,
    /// The sum of the captured payments.
    pub paid_total: i64,
    /// The sum of the change returned.
    pub change_total: i64,
    /// When the snapshot was written.
    pub created_at: Timestamp,
}
