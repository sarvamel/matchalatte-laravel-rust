//! The order surface: a thin contract over the cashier that owns order state.

use lecibangkok_laravel::{
    AddLine as CashierLine, Cashier, NewOrder as CashierOrder, Payment as CashierPayment, Refund,
};

use crate::engine::convert::{
    channel, discount_view, fulfillment_view, line_view, order_error, order_view, payment_method, payment_view,
    refund_view, totals_view,
};
use crate::structs::{
    CafeError, CafeResult, DiscountView, FulfillmentView, LineView, NewLine, NewOrder, NewPayment, NewRefund, OrderId,
    OrderView, PaymentView, RefundView, ShiftId, TotalsView,
};

/// The order use cases, owned by `matchalatte` at the contract boundary.
#[derive(Clone, Debug)]
pub struct Orders {
    cashier: Cashier,
}

impl Orders {
    pub(crate) fn new(cashier: Cashier) -> Self {
        Self { cashier }
    }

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

    /// Confirms a draft order.
    pub async fn confirm(&self, order_id: OrderId, idempotency_key: &str) -> CafeResult<OrderView> {
        self.cashier
            .confirm(order_id.get(), idempotency_key)
            .await
            .map(order_view)
            .map_err(order_error)
    }

    /// Captures a payment against a confirmed order.
    pub async fn pay(&self, order_id: OrderId, input: NewPayment) -> CafeResult<PaymentView> {
        let mut payment = CashierPayment::new(payment_method(input.method), input.amount, input.currency);

        payment.reference = input.reference;
        payment.idempotency_key = input.idempotency_key;

        self.cashier
            .pay(order_id.get(), payment)
            .await
            .map(payment_view)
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

    /// Refunds an order or part of it.
    pub async fn refund(&self, order_id: OrderId, input: NewRefund) -> CafeResult<RefundView> {
        let mut refund = Refund::new(input.reason);

        refund.lines = input.lines.map(|lines| lines.into_iter().map(Into::into).collect());
        refund.amount = input.amount;
        refund.method = input.method.map(payment_method);
        refund.payment_id = input.payment_id.map(Into::into);
        refund.idempotency_key = input.idempotency_key;

        self.cashier
            .refund(order_id.get(), refund)
            .await
            .map(refund_view)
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

    /// The current money totals of an order.
    pub async fn totals(&self, order_id: OrderId) -> CafeResult<TotalsView> {
        self.cashier
            .totals(order_id.get())
            .await
            .map(totals_view)
            .map_err(order_error)
    }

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
