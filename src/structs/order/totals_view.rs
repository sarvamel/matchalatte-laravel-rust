//! The money totals of an order.

/// The money totals of an order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TotalsView {
    /// The sum of line subtotals.
    pub subtotal: i64,
    /// The total discount.
    pub discount_total: i64,
    /// The total service charge.
    pub service_total: i64,
    /// The total tax.
    pub tax_total: i64,
    /// The rounding adjustment.
    pub rounding_total: i64,
    /// The amount the customer owes.
    pub grand_total: i64,
    /// The sum of captured payments.
    pub paid_total: i64,
    /// The change returned to the customer.
    pub change_total: i64,
}
