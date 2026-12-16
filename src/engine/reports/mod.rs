//! The reporting surface: read models and immutable snapshots.

use crate::engine::orders::Orders;

mod snapshot;
mod summary;

/// Cross-domain read models at the contract boundary.
#[derive(Clone, Debug)]
pub struct Reports {
    orders: Orders,
}

impl Reports {
    pub(crate) fn new(orders: Orders) -> Self {
        Self { orders }
    }
}
