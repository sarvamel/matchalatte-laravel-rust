//! The order after fulfillment and the kitchen records it wrote.

use super::fulfillment_line_view::FulfillmentLineView;
use super::order_view::OrderView;

/// The order after fulfillment and the kitchen records it wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FulfillmentView {
    /// The fulfilled order.
    pub order: OrderView,
    /// The kitchen fulfillments for prepared lines.
    pub fulfillments: Vec<FulfillmentLineView>,
}
