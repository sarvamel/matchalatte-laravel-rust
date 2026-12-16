//! Draft order concerns: opening orders, lines, coupons, and voiding.

use lecibangkok_laravel::{AddLine as CashierLine, NewOrder as CashierOrder};

use super::Orders;
use crate::engine::convert::{channel, discount_view, line_view, order_error, order_view};
use crate::structs::{CafeResult, DiscountView, LineView, NewLine, NewOrder, OrderId, OrderView};

impl Orders {
    /// Opens a draft order.
    pub async fn open(&self, input: NewOrder) -> CafeResult<OrderView> {
        let mut order = CashierOrder::new(
            input.outlet_id.get(),
            input.register_id.get(),
            input.shift_id.get(),
            channel(input.channel),
            input.currency,
        );

        order.customer_contact_id = input.customer_contact_id.map(Into::into);
        order.member_id = input.member_id.map(Into::into);
        order.notes = input.notes;

        self.cashier.open(order).await.map(order_view).map_err(order_error)
    }

    /// Adds a line to a draft order.
    pub async fn add_line(&self, order_id: OrderId, input: NewLine) -> CafeResult<LineView> {
        let mut line = CashierLine::new(input.item_id.get(), input.quantity);

        line.variant_id = input.variant_id.map(Into::into);
        line.modifier_ids = input.modifier_ids.into_iter().map(Into::into).collect();
        line.notes = input.notes;

        self.cashier
            .add_line(order_id.get(), line)
            .await
            .map(line_view)
            .map_err(order_error)
    }

    /// Redeems a coupon against a draft order.
    pub async fn apply_coupon(&self, order_id: OrderId, code: &str) -> CafeResult<DiscountView> {
        self.cashier
            .apply_coupon(order_id.get(), code, None)
            .await
            .map(discount_view)
            .map_err(order_error)
    }

    /// Voids an order before it is fulfilled and returns captured payments.
    ///
    /// Voiding a void order returns it unchanged. A fulfilled or refunded order
    /// cannot be voided.
    pub async fn void(&self, order_id: OrderId, reason: &str) -> CafeResult<OrderView> {
        self.cashier
            .void(order_id.get(), reason)
            .await
            .map(order_view)
            .map_err(order_error)
    }
}
