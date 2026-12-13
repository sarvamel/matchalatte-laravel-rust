//! The cafe public contract: identifiers, inputs, views, enums, and errors.
//!
//! Every type here belongs to `matchalatte`. A lower package type never appears
//! in these definitions. Each file holds one declaration; every enum stays
//! under `enums/`, and a resource with several structs is a directory.

mod enums;
mod error;
mod ids;

mod day_close;
mod kitchen;
mod onboarding;
mod order;
mod procurement;
mod reconciliation;
mod report_snapshot;
mod stocktake;

mod expired_points_view;
mod item_view;
mod sales_summary_view;
mod shift_summary_view;

pub use day_close::{DayCloseView, NewDayClose};
pub use enums::{
    BatchStatus, CafeError, Channel, ItemKind, OnboardingStatus, OrderStatus, PaymentMethod, ReconciliationStatus,
    ReportKind, ShiftStatus, StocktakeStatus,
};
pub use error::CafeResult;
pub use expired_points_view::ExpiredPointsView;
pub use ids::{
    BatchId, ContactId, ItemId, LineId, MemberId, ModifierId, OrderId, OutletId, PaymentId, RecipeId, RefundId,
    RegisterId, ShiftId, VariantId,
};
pub use item_view::ItemView;
pub use kitchen::{BatchMovementView, BatchView, NewBatch};
pub use onboarding::{NewOnboarding, OnboardingView};
pub use order::{
    DiscountView, FulfillmentLineView, FulfillmentView, LineView, NewLine, NewOrder, NewPayment, NewRefund, OrderView,
    PaymentView, RefundView, SaleInput, SaleLine, SaleResult, TotalsView,
};
pub use procurement::{NewReceipt, NewReceiptLine, ReceiptView};
pub use reconciliation::{NewReconciliation, ReconciliationFindingView, ReconciliationView};
pub use report_snapshot::{NewReportSnapshot, ReportSnapshotView};
pub use sales_summary_view::SalesSummaryView;
pub use shift_summary_view::ShiftSummaryView;
pub use stocktake::{NewStocktake, StocktakeCount, StocktakeLineView, StocktakeView};
