//! The outlet surface: shift opening and closing driven by the outlet package.

use jeruknipis_laravel::Outlets as OutletService;

use crate::engine::convert::{outlet_error, shift_summary_view, shift_view};
use crate::structs::{CafeResult, NewShift, ShiftId, ShiftSummaryView, ShiftView};

/// The outlet use cases at the contract boundary.
#[derive(Clone, Copy, Debug, Default)]
pub struct Outlets;

impl Outlets {
    /// An outlet handle with no state.
    pub fn new() -> Self {
        Self
    }

    /// Opens a shift on a register with the given opening float.
    pub async fn open_shift(&self, input: NewShift) -> CafeResult<ShiftView> {
        let shift = jeruknipis_laravel::OpenShift {
            key: input.key,
            outlet_id: input.outlet_id.get(),
            register_id: input.register_id.get(),
            staff_contact_id: input.staff_contact_id.get(),
            opening_float: input.opening_float,
        };

        OutletService::new()
            .open_shift(shift)
            .await
            .map(shift_view)
            .map_err(outlet_error)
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
