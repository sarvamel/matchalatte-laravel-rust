//! A discount applied to an order.

/// A discount applied to an order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscountView {
    /// The normalized coupon code.
    pub code: String,
    /// The subtotal the discount applied to.
    pub subtotal: i64,
    /// The discount in minor units.
    pub discount: i64,
    /// The subtotal after the discount.
    pub total: i64,
    /// The three-letter currency code.
    pub currency: String,
}
