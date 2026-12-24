//! Draft order concerns: opening orders, lines, coupons, and voiding.

use lecibangkok_laravel::{AddLine as CashierLine, NewOrder as CashierOrder};
use nanasmuda_laravel::Redeemer;

use super::Orders;
use crate::engine::convert::{channel, discount_view, line_view, order_error, order_view};
use crate::structs::{CafeError, CafeResult, DiscountView, LineView, NewLine, NewOrder, OrderId, OrderView};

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
    ///
    /// The redeemer is the order's loyalty member when enrolled, else its
    /// customer contact, else the order itself (the cashier's fallback), so
    /// per-user coupon limits count per member or customer across orders.
    pub async fn apply_coupon(&self, order_id: OrderId, code: &str) -> CafeResult<DiscountView> {
        let order = self
            .cashier
            .find_order(order_id.get())
            .await
            .map_err(order_error)?
            .ok_or(CafeError::NotFound {
                entity: "order",
                id: order_id.get(),
            })?;

        let redeemer = order
            .member_id
            .map(|id| Redeemer::new("member", id))
            .or_else(|| order.customer_contact_id.map(|id| Redeemer::new("customer", id)));

        self.cashier
            .apply_coupon(order_id.get(), code, redeemer)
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
