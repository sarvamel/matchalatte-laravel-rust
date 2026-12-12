//! The cafe public contract: identifiers, inputs, views, enums, and errors.
//!
//! Every type here belongs to `matchalatte`. A lower package type never appears
//! in these definitions.

mod catalog;
mod error;
mod ids;
mod kitchen;
mod loyalty;
mod operations;
mod order;
mod outlets;
mod procurement;
mod reports;
pub use catalog::{ItemKind, ItemView};
pub use error::{CafeError, CafeResult};
pub use ids::{
    BatchId, ContactId, ItemId, LineId, MemberId, ModifierId, OrderId, OutletId, PaymentId, RecipeId, RefundId,
    RegisterId, ShiftId, VariantId,
};
pub use kitchen::{BatchMovementView, BatchStatus, BatchView, NewBatch};
pub use loyalty::ExpiredPointsView;
pub use operations::{
    DayCloseView, NewDayClose, NewOnboarding, NewReconciliation, NewReportSnapshot, NewStocktake, OnboardingStatus,
    OnboardingView, ReconciliationFindingView, ReconciliationStatus, ReconciliationView, ReportKind,
    ReportSnapshotView, StocktakeCount, StocktakeLineView, StocktakeStatus, StocktakeView,
};
pub use order::{
    Channel, DiscountView, FulfillmentLineView, FulfillmentView, LineView, NewLine, NewOrder, NewPayment, NewRefund,
    OrderStatus, OrderView, PaymentMethod, PaymentView, RefundView, SaleInput, SaleLine, SaleResult, TotalsView,
};
pub use outlets::{ShiftStatus, ShiftSummaryView};
pub use procurement::{NewReceipt, NewReceiptLine, ReceiptView};
pub use reports::SalesSummaryView;
