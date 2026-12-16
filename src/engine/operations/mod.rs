//! Cross-domain operational tasks: day close, stocktake, reconciliation, and
//! onboarding.
//!
//! Each task reads the packages that own the records and writes only state that
//! has no owner below `matchalatte`. Owner writes go through the owner service;
//! no table is updated directly.

use lecibangkok_laravel::Cashier;

use crate::engine::convert::db_error;
use crate::structs::{CafeError, CafeResult};

mod close_day;
mod day_totals;
mod onboard;
mod reconcile;
mod stocktake;

/// The operational use cases at the contract boundary.
#[derive(Clone, Debug)]
pub struct Operations {
    cashier: Cashier,
}

impl Operations {
    pub(crate) fn new(cashier: Cashier) -> Self {
        Self { cashier }
    }
}

pub(super) fn resolve<T>(outcome: laravel::Result<T>) -> CafeResult<T> {
    outcome.map_err(|error| {
        error
            .downcast_ref::<CafeError>()
            .cloned()
            .unwrap_or_else(|| db_error(error))
    })
}
