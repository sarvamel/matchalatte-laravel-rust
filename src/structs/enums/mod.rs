//! Enums owned by the cafe public contract.
//!
//! Each enum is its own file. An enum that types a lower package value keeps
//! the mapping at its boundary; no dependency type appears in the variant list.

mod batch_status;
mod cafe_error;
mod channel;
mod item_kind;
mod onboarding_status;
mod order_status;
mod payment_method;
mod reconciliation_status;
mod report_kind;
mod shift_status;
mod stocktake_status;

pub use batch_status::BatchStatus;
pub use cafe_error::CafeError;
pub use channel::Channel;
pub use item_kind::ItemKind;
pub use onboarding_status::OnboardingStatus;
pub use order_status::OrderStatus;
pub use payment_method::PaymentMethod;
pub use reconciliation_status::ReconciliationStatus;
pub use report_kind::ReportKind;
pub use shift_status::ShiftStatus;
pub use stocktake_status::StocktakeStatus;
