//! Rows for state that only exists at the cross-domain level.
//!
//! Each row records a period, a status, or an aggregate. A row never copies an
//! order line, a stock balance, or a catalogue item owned by a lower package.

mod day_close;
mod onboarding_run;
mod reconciliation;
mod reconciliation_finding;
mod report_snapshot;
mod stocktake;
mod stocktake_line;

pub use day_close::DayClose;
pub use onboarding_run::OnboardingRun;
pub use reconciliation::Reconciliation;
pub use reconciliation_finding::ReconciliationFinding;
pub use report_snapshot::ReportSnapshot;
pub use stocktake::Stocktake;
pub use stocktake_line::StocktakeLine;
