//! Boundary conversions between the cafe contract and lower packages.
//!
//! Nothing in this module is public. It maps dependency records into contract
//! views and classifies dependency failures into [`CafeError`].

mod catalog;
mod contacts;
mod errors;
mod kitchen;
mod order;
mod order_views;
mod outlets;

pub(crate) use catalog::{item_view, price_view, product_view, variant_view};
pub(crate) use contacts::contact_view;
pub(crate) use errors::{
    catalog_error, contacts_error, db_error, kitchen_error, ledger_error, loyalty_error, order_error, outlet_error,
    procurement_error, recipes_error,
};
pub(crate) use kitchen::{batch_view, recipe_view};
pub(crate) use order::{channel, channel_view, order_view, payment_method};
pub(crate) use order_views::{discount_view, fulfillment_view, line_view, payment_view, refund_view, totals_view};
pub(crate) use outlets::{shift_summary_view, shift_view};
