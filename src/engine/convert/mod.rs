//! Boundary conversions between the cafe contract and lower packages.
//!
//! Nothing in this module is public. It maps dependency records into contract
//! views and classifies dependency failures into [`CafeError`].

mod catalog;
mod errors;
mod kitchen;
mod order;
mod order_views;
mod outlets;

pub(crate) use catalog::item_view;
pub(crate) use errors::{
    catalog_error, db_error, kitchen_error, ledger_error, loyalty_error, order_error, outlet_error, procurement_error,
};
pub(crate) use kitchen::batch_view;
pub(crate) use order::{channel, order_view, payment_method};
pub(crate) use order_views::{discount_view, fulfillment_view, line_view, payment_view, refund_view, totals_view};
pub(crate) use outlets::shift_summary_view;
