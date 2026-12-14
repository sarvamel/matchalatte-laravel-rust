//! Dependency failures classified into the cafe contract's error type.

mod backend;
mod contacts;
mod kitchen;
mod ledger;
mod order;
mod outlet;
mod procurement;
mod recipes;

pub(crate) use backend::{catalog_error, db_error, loyalty_error};
pub(crate) use contacts::contacts_error;
pub(crate) use kitchen::kitchen_error;
pub(crate) use ledger::ledger_error;
pub(crate) use order::order_error;
pub(crate) use outlet::outlet_error;
pub(crate) use procurement::procurement_error;
pub(crate) use recipes::recipes_error;
