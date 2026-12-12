//! Reporting read models owned by the cafe contract.

/// Aggregated sales over a set of orders.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SalesSummaryView {
    /// How many orders were counted.
    pub order_count: usize,
    /// The sum of the grand totals.
    pub grand_total: i64,
    /// The sum of captured payments.
    pub paid_total: i64,
    /// The sum of refund-friendly changes.
    pub change_total: i64,
}
