//! Cross-domain events dispatched after the owning write commits.
//!
//! Each event carries the contract view the operation returned. Domain
//! events for orders, stock, and shifts keep coming from their owning
//! packages and are not re-emitted here.

use laravel::event::Event;

use crate::structs::{DayCloseView, OnboardingView, ReconciliationView, ReportSnapshotView, StocktakeView};

/// A business day was closed and its totals recorded.
#[derive(Clone, Debug, Event)]
pub struct DayClosed {
    /// The recorded day close.
    pub day_close: DayCloseView,
}

/// A stocktake session was closed and its variances posted.
#[derive(Clone, Debug, Event)]
pub struct StocktakeClosed {
    /// The closed session with its counted lines.
    pub stocktake: StocktakeView,
}

/// A reconciliation run completed and its findings were recorded.
#[derive(Clone, Debug, Event)]
pub struct ReconciliationCompleted {
    /// The completed run with its findings.
    pub reconciliation: ReconciliationView,
}

/// A report snapshot was written.
#[derive(Clone, Debug, Event)]
pub struct ReportSnapshotWritten {
    /// The written snapshot.
    pub snapshot: ReportSnapshotView,
}

/// An outlet onboarding run completed.
#[derive(Clone, Debug, Event)]
pub struct OnboardingCompleted {
    /// The completed onboarding run.
    pub onboarding: OnboardingView,
}
