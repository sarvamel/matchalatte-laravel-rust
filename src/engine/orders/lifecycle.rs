//! Order lifecycle concerns: confirming and fulfilling paid orders.

use super::Orders;
use crate::engine::convert::{fulfillment_view, order_error, order_view};
use crate::structs::{CafeResult, FulfillmentView, OrderId, OrderView};

impl Orders {
    /// Confirms a draft order.
    pub async fn confirm(&self, order_id: OrderId, idempotency_key: &str) -> CafeResult<OrderView> {
        self.cashier
            .confirm(order_id.get(), idempotency_key)
            .await
            .map(order_view)
            .map_err(order_error)
    }

    /// Fulfills a paid order and returns its kitchen records.
    pub async fn fulfill(&self, order_id: OrderId, idempotency_key: &str) -> CafeResult<FulfillmentView> {
        self.cashier
            .fulfill(order_id.get(), idempotency_key)
            .await
            .map(fulfillment_view)
            .map_err(order_error)
    }
}
