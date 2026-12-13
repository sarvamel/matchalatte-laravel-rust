//! The outlet surface: shift closing driven by the outlet package.

use jeruknipis_laravel::Outlets as OutletService;

use crate::engine::convert::{outlet_error, shift_summary_view};
use crate::structs::{CafeResult, ShiftId, ShiftSummaryView};

/// The outlet use cases at the contract boundary.
#[derive(Clone, Copy, Debug, Default)]
pub struct Outlets;

impl Outlets {
    /// An outlet handle with no state.
    pub fn new() -> Self {
        Self
    }

    /// Closes a shift and returns its cash reconciliation.
    pub async fn close_shift(&self, shift_id: ShiftId, counted_cash: i64) -> CafeResult<ShiftSummaryView> {
        OutletService::new()
            .close_shift(shift_id.get(), counted_cash)
            .await
            .map(shift_summary_view)
            .map_err(outlet_error)
    }
}
