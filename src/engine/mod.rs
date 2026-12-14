//! Cross-domain use cases and the `Cafe` facade.
//!
//! The engine composes tasks that already have an owner. It never holds order,
//! stock, or catalog state of its own.

mod cafe;
mod catalog;
mod contacts;
mod kitchen;
mod loyalty;
mod operations;
mod orders;
mod outlets;
mod procurement;
mod reports;

mod convert;

pub use cafe::Cafe;
pub use catalog::Catalog;
pub use contacts::Contacts;
pub use kitchen::Kitchen;
pub use loyalty::Loyalty;
pub use operations::Operations;
pub use orders::Orders;
pub use outlets::Outlets;
pub use procurement::Procurement;
pub use reports::Reports;
