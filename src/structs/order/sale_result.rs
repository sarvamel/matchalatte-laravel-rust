//! The result of a completed sale.

use super::fulfillment_view::FulfillmentView;
use super::order_view::OrderView;
use super::payment_view::PaymentView;

/// The result of a completed sale.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaleResult {
    /// The order after payment.
    pub order: OrderView,
    /// The captured payments.
    pub payments: Vec<PaymentView>,
    /// The fulfillment, when the sale asked for one.
    pub fulfillment: Option<FulfillmentView>,
}
