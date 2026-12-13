//! One disagreement found by a reconciliation.

/// One disagreement found by a reconciliation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconciliationFindingView {
    /// What disagreed: `payment_mismatch`, `missing_item`, or
    /// `missing_ledger_account`.
    pub kind: String,
    /// The record the finding points at.
    pub reference: String,
}
