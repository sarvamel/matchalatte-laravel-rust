//! Orchestration crate for the cafe backend.
//!
//! [`register`] wires every package provider into one application, [`Cafe`] is
//! the entry point for cross-domain use cases, and the public types in this
//! crate own every identifier, input, view, and error a caller sees. A lower
//! package type never appears in a public signature.
//!
//! ```no_run
//! use laravel::Application;
//! use matchalatte_laravel::register;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         register(providers);
//!     })
//!     .create();
//! ```

mod config;
mod engine;
mod models;
mod provider;
mod structs;

pub use config::MatchalatteConfig;
pub use engine::{Cafe, Catalog, Kitchen, Loyalty, Operations, Orders, Outlets, Procurement, Reports};
pub use provider::{MatchalatteServiceProvider, register};
pub use structs::{
    BatchId, BatchMovementView, BatchStatus, BatchView, CafeError, CafeResult, Channel, ContactId, DayCloseView,
    DiscountView, ExpiredPointsView, FulfillmentLineView, FulfillmentView, ItemId, ItemKind, ItemView, LineId,
    LineView, MemberId, ModifierId, NewBatch, NewDayClose, NewLine, NewOnboarding, NewOrder, NewPayment, NewReceipt,
    NewReceiptLine, NewReconciliation, NewRefund, NewReportSnapshot, NewStocktake, OnboardingStatus, OnboardingView,
    OrderId, OrderStatus, OrderView, OutletId, PaymentId, PaymentMethod, PaymentView, ReceiptView, RecipeId,
    ReconciliationFindingView, ReconciliationStatus, ReconciliationView, RefundId, RefundView, RegisterId, ReportKind,
    ReportSnapshotView, SaleInput, SaleLine, SaleResult, SalesSummaryView, ShiftId, ShiftStatus, ShiftSummaryView,
    StocktakeCount, StocktakeLineView, StocktakeStatus, StocktakeView, TotalsView, VariantId,
};
