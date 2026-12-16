//! Order lookup concerns: finding orders by id or shift.

use super::Orders;
use crate::engine::convert::{order_error, order_view};
use crate::structs::{CafeError, CafeResult, OrderId, OrderView, ShiftId};

impl Orders {
    /// Finds an order, or reports that it does not exist.
    pub async fn get(&self, order_id: OrderId) -> CafeResult<OrderView> {
        self.find(order_id).await?.ok_or(CafeError::NotFound {
            entity: "order",
            id: order_id.get(),
        })
    }

    /// Finds an order, when it exists.
    pub async fn find(&self, order_id: OrderId) -> CafeResult<Option<OrderView>> {
        self.cashier
            .find_order(order_id.get())
            .await
            .map(|order| order.map(order_view))
            .map_err(order_error)
    }

    /// Lists the orders opened on a shift in write order.
    pub async fn for_shift(&self, shift_id: ShiftId) -> CafeResult<Vec<OrderView>> {
        self.cashier
            .orders_for_shift(shift_id.get())
            .await
            .map(|orders| orders.into_iter().map(order_view).collect())
            .map_err(order_error)
    }
}
