//! The order surface: a thin contract over the cashier that owns order state.

use lecibangkok_laravel::Cashier;

mod draft;
mod lifecycle;
mod lookup;
mod payment;

/// The order use cases, owned by `matchalatte` at the contract boundary.
#[derive(Clone, Debug)]
pub struct Orders {
    cashier: Cashier,
}

impl Orders {
    pub(crate) fn new(cashier: Cashier) -> Self {
        Self { cashier }
    }
}
