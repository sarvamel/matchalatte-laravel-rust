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
