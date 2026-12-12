//! Types for the cross-domain operational tasks: day close, stocktake,
//! reconciliation, report snapshots, and onboarding.
//!
//! The inputs describe the period and the owner records to read. The views
//! report state that `matchalatte` owns or computed; no lower package type
//! appears here.

use laravel::time::Timestamp;

use super::ids::{ItemId, OutletId, RegisterId, ShiftId};

/// The state of a stocktake session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StocktakeStatus {
    /// Counting is in progress.
    Open,
    /// Counts are posted and the session is final.
    Closed,
}

/// The result of a reconciliation run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReconciliationStatus {
    /// Every compared value agreed.
    Balanced,
    /// At least one finding was reported.
    Findings,
}

/// A report that can be snapshotted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReportKind {
    /// Order and payment totals.
    Sales,
}

impl ReportKind {
    /// The name stored in the `report` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sales => "sales",
        }
    }
}

/// The state of an onboarding run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OnboardingStatus {
    /// The outlet and its first register exist.
    Completed,
}

/// The values needed to close one business day.
#[derive(Clone, Debug)]
pub struct NewDayClose {
    /// The stable close key.
    pub key: String,
    /// The outlet the day belongs to.
    pub outlet_key: String,
    /// The business date, `YYYY-MM-DD`.
    pub business_date: String,
    /// The shifts that traded during the day.
    pub shift_ids: Vec<ShiftId>,
    /// The cash counted in the drawer.
    pub counted_cash: i64,
}

impl NewDayClose {
    /// A day close over `shift_ids` with no counted cash yet.
    pub fn new(
        key: impl Into<String>,
        outlet_key: impl Into<String>,
        business_date: impl Into<String>,
        shift_ids: impl IntoIterator<Item = ShiftId>,
    ) -> Self {
        Self {
            key: key.into(),
            outlet_key: outlet_key.into(),
            business_date: business_date.into(),
            shift_ids: shift_ids.into_iter().collect(),
            counted_cash: 0,
        }
    }

    /// Set the cash counted in the drawer.
    pub fn counted_cash(mut self, counted_cash: i64) -> Self {
        self.counted_cash = counted_cash;
        self
    }
}

/// One closed business day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayCloseView {
    /// The close identifier.
    pub id: i64,
    /// The stable close key.
    pub key: String,
    /// The outlet the day belongs to.
    pub outlet_key: String,
    /// The business date, `YYYY-MM-DD`.
    pub business_date: String,
    /// How many orders the day counted.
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
    /// When the day was closed, in RFC 3339.
    pub closed_at: String,
}

/// One item counted in a stocktake.
#[derive(Clone, Debug)]
pub struct StocktakeCount {
    /// The counted catalogue item.
    pub item_id: ItemId,
    /// The quantity a person counted in the item's base unit.
    pub counted_quantity: i64,
}

impl StocktakeCount {
    /// A count of `counted_quantity` for `item_id`.
    pub fn new(item_id: ItemId, counted_quantity: i64) -> Self {
        Self {
            item_id,
            counted_quantity,
        }
    }
}

/// The values needed to open a stocktake session.
#[derive(Clone, Debug)]
pub struct NewStocktake {
    /// The stable session key.
    pub key: String,
    /// The outlet being counted.
    pub outlet_key: String,
    /// The counted items.
    pub counts: Vec<StocktakeCount>,
}

impl NewStocktake {
    /// A session at `outlet_key` with no counts yet.
    pub fn new(key: impl Into<String>, outlet_key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            outlet_key: outlet_key.into(),
            counts: Vec::new(),
        }
    }

    /// Count `counted_quantity` of `item_id`.
    pub fn count(mut self, item_id: ItemId, counted_quantity: i64) -> Self {
        self.counts.push(StocktakeCount::new(item_id, counted_quantity));
        self
    }
}

/// One counted item as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StocktakeLineView {
    /// The line identifier.
    pub id: i64,
    /// The counted catalogue item.
    pub item_id: ItemId,
    /// The quantity the ledger reported when the session opened.
    pub expected_quantity: i64,
    /// The quantity a person counted.
    pub counted_quantity: i64,
    /// The counted quantity minus the expected quantity.
    pub difference: i64,
}

/// A stocktake session as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StocktakeView {
    /// The session identifier.
    pub id: i64,
    /// The stable session key.
    pub key: String,
    /// The outlet being counted.
    pub outlet_key: String,
    /// The session state.
    pub status: StocktakeStatus,
    /// The counted items.
    pub lines: Vec<StocktakeLineView>,
}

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

/// One disagreement found by a reconciliation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconciliationFindingView {
    /// What disagreed: `payment_mismatch`, `missing_item`, or
    /// `missing_ledger_account`.
    pub kind: String,
    /// The record the finding points at.
    pub reference: String,
}

/// A reconciliation run as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconciliationView {
    /// The run identifier.
    pub id: i64,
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

/// A written report snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportSnapshotView {
    /// The snapshot identifier.
    pub id: i64,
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

/// The values needed to onboard an outlet.
#[derive(Clone, Debug)]
pub struct NewOnboarding {
    /// The stable run key.
    pub key: String,
    /// The outlet key to create.
    pub outlet_key: String,
    /// The outlet display name.
    pub outlet_name: String,
    /// The outlet IANA timezone.
    pub timezone: String,
    /// The outlet currency.
    pub currency: String,
    /// The first register key.
    pub register_key: String,
    /// The first register name.
    pub register_name: String,
    /// The default tax rate in basis points.
    pub tax_rate_bps: i64,
    /// The default service charge in basis points.
    pub service_charge_bps: i64,
}

impl NewOnboarding {
    /// An outlet with one register named after its key.
    pub fn new(
        key: impl Into<String>,
        outlet_key: impl Into<String>,
        outlet_name: impl Into<String>,
        timezone: impl Into<String>,
        currency: impl Into<String>,
        register_key: impl Into<String>,
    ) -> Self {
        let register_key = register_key.into();

        Self {
            key: key.into(),
            outlet_key: outlet_key.into(),
            outlet_name: outlet_name.into(),
            timezone: timezone.into(),
            currency: currency.into(),
            register_name: register_key.clone(),
            register_key,
            tax_rate_bps: 0,
            service_charge_bps: 0,
        }
    }

    /// Set the first register's display name.
    pub fn register_name(mut self, name: impl Into<String>) -> Self {
        self.register_name = name.into();
        self
    }

    /// Set the default tax rate in basis points.
    pub fn tax_rate_bps(mut self, rate: i64) -> Self {
        self.tax_rate_bps = rate;
        self
    }

    /// Set the default service charge in basis points.
    pub fn service_charge_bps(mut self, rate: i64) -> Self {
        self.service_charge_bps = rate;
        self
    }
}

/// An onboarding run as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnboardingView {
    /// The run identifier.
    pub id: i64,
    /// The stable run key.
    pub key: String,
    /// The outlet key the run created.
    pub outlet_key: String,
    /// The created outlet.
    pub outlet_id: OutletId,
    /// The opened register.
    pub register_id: RegisterId,
    /// The run state.
    pub status: OnboardingStatus,
}
