//! The core backend engine for a coffee shop.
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
mod events;
mod models;
mod provider;
mod structs;

pub use config::MatchalatteConfig;
pub use engine::{Cafe, Catalog, Contacts, Kitchen, Loyalty, Operations, Orders, Outlets, Procurement, Reports};
pub use events::{DayClosed, OnboardingCompleted, ReconciliationCompleted, ReportSnapshotWritten, StocktakeClosed};
pub use provider::{MatchalatteServiceProvider, register};
pub use structs::{
    BatchId, BatchMovementView, BatchStatus, BatchView, CafeError, CafeResult, Channel, ContactId, ContactKind,
    ContactView, DayCloseId, DayCloseView, DiscountView, ExpiredPointsView, FulfillmentLineView, FulfillmentView,
    ItemId, ItemKind, ItemView, LineId, LineView, MemberId, ModifierId, NewBatch, NewContact, NewDayClose, NewItem,
    NewLine, NewOnboarding, NewOrder, NewPayment, NewPrice, NewProduct, NewPurchaseOrder, NewPurchaseOrderLine,
    NewReceipt, NewReceiptLine, NewRecipe, NewRecipeLine, NewReconciliation, NewRefund, NewReportSnapshot, NewShift,
    NewStocktake, NewVariant, OnboardingRunId, OnboardingStatus, OnboardingView, OrderId, OrderStatus, OrderView,
    OutletId, PaymentId, PaymentMethod, PaymentView, PriceId, PriceView, ProductId, ProductView, PurchaseOrderId,
    PurchaseOrderLineId, PurchaseOrderLineView, PurchaseOrderStatus, PurchaseOrderView, ReceiptView, RecipeId,
    RecipeView, ReconciliationFindingView, ReconciliationId, ReconciliationStatus, ReconciliationView, RefundId,
    RefundView, RegisterId, ReportKind, ReportSnapshotId, ReportSnapshotView, SaleInput, SaleLine, SaleResult,
    SalesSummaryView, ShiftId, ShiftStatus, ShiftSummaryView, ShiftView, StockMode, StocktakeCount, StocktakeId,
    StocktakeLineId, StocktakeLineView, StocktakeStatus, StocktakeView, TotalsView, VariantId, VariantView,
};
