//! Shift summaries and their contract view.

use crate::structs::{ShiftStatus, ShiftSummaryView};

pub(crate) fn shift_summary_view(summary: jeruknipis_laravel::ShiftSummary) -> ShiftSummaryView {
    ShiftSummaryView {
        shift_id: summary.shift.id.into(),
        status: ShiftStatus::from_dependency(summary.shift.status),
        expected_cash: summary.expected_cash,
        counted_cash: summary.counted_cash,
        difference: summary.difference,
    }
}

pub(crate) fn shift_view(shift: jeruknipis_laravel::Shift) -> crate::structs::ShiftView {
    crate::structs::ShiftView {
        id: shift.id.into(),
        key: shift.key,
        outlet_id: shift.outlet_id.into(),
        register_id: shift.register_id.into(),
        staff_contact_id: shift.staff_contact_id.into(),
        status: ShiftStatus::from_dependency(shift.status),
        opening_float: shift.opening_float,
        expected_cash: shift.expected_cash,
    }
}
