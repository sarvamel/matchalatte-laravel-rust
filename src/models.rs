//! Rows for state that only exists at the cross-domain level.
//!
//! Each row records a period, a status, or an aggregate. A row never copies an
//! order line, a stock balance, or a catalogue item owned by a lower package.

use laravel::model::model;
use laravel::time::Timestamp;

/// One closed business day for an outlet.
#[model(table = "matchalatte_day_closes")]
pub struct DayClose {
    /// The primary key.
    pub id: i64,
    /// The stable close key.
    pub key: String,
    /// The outlet the period belongs to.
    pub outlet_key: String,
    /// The business date, `YYYY-MM-DD`.
    pub business_date: String,
    /// How many orders the period counted.
    pub order_count: i64,
    /// The sum of the counted orders' grand totals.
    pub sales_total: i64,
    /// The sum of the captured payments.
    pub payments_total: i64,
    /// The sum of the paid-out refunds.
    pub refund_total: i64,
    /// The cash the drawer should hold.
    pub expected_cash: i64,
    /// The cash counted at closing.
    pub counted_cash: i64,
    /// The counted cash minus the expected cash.
    pub difference: i64,
    /// The close state.
    pub status: String,
    /// When the day was closed.
    pub closed_at: Timestamp,
    /// When the row was created.
    pub created_at: Timestamp,
    /// When the row was last updated.
    pub updated_at: Timestamp,
}

/// One stocktake session at an outlet.
#[model(table = "matchalatte_stocktakes")]
pub struct Stocktake {
    /// The primary key.
    pub id: i64,
    /// The stable session key.
    pub key: String,
    /// The outlet being counted.
    pub outlet_key: String,
    /// The session state: `open` or `closed`.
    pub status: String,
    /// When the session opened.
    pub opened_at: Timestamp,
    /// When the session closed.
    pub closed_at: Option<Timestamp>,
    /// When the row was created.
    pub created_at: Timestamp,
    /// When the row was last updated.
    pub updated_at: Timestamp,
}

/// One counted item in a stocktake session.
#[model(table = "matchalatte_stocktake_lines")]
pub struct StocktakeLine {
    /// The primary key.
    pub id: i64,
    /// The session that owns the line.
    pub stocktake_id: i64,
    /// The counted catalogue item.
    pub item_id: i64,
    /// The quantity the ledger reported when the session opened.
    pub expected_quantity: i64,
    /// The quantity a person counted.
    pub counted_quantity: i64,
    /// The counted quantity minus the expected quantity.
    pub difference: i64,
    /// When the row was created.
    pub created_at: Timestamp,
    /// When the row was last updated.
    pub updated_at: Timestamp,
}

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

/// One onboarding run for an outlet.
#[model(table = "matchalatte_onboarding_runs")]
pub struct OnboardingRun {
    /// The primary key.
    pub id: i64,
    /// The stable run key.
    pub key: String,
    /// The outlet being created.
    pub outlet_key: String,
    /// The outlet the run created.
    pub outlet_id: Option<i64>,
    /// The first register the run opened.
    pub register_id: Option<i64>,
    /// The last step the run reached.
    pub step: String,
    /// The run state: `completed` or `failed`.
    pub status: String,
    /// What the run wrote, for support.
    pub outcome: Option<String>,
    /// When the run started.
    pub started_at: Timestamp,
    /// When the run finished.
    pub finished_at: Option<Timestamp>,
    /// When the row was created.
    pub created_at: Timestamp,
    /// When the row was last updated.
    pub updated_at: Timestamp,
}
