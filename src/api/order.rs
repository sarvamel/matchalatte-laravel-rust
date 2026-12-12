//! Order, payment, and refund types owned by the cafe contract.

use super::ids::{
    ContactId, ItemId, LineId, MemberId, ModifierId, OrderId, OutletId, PaymentId, RecipeId, RefundId, RegisterId,
    ShiftId, VariantId,
};

/// Where an order is served.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Channel {
    /// Eaten in the outlet.
    DineIn,
    /// Taken away.
    Takeaway,
    /// Delivered.
    Delivery,
}

/// The state of an order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OrderStatus {
    /// Being built at the register.
    Draft,
    /// Confirmed and awaiting payment.
    Confirmed,
    /// Fully paid and awaiting fulfillment.
    Paid,
    /// Handed to the customer.
    Fulfilled,
    /// Some lines were refunded.
    PartiallyRefunded,
    /// Every active line was refunded.
    Refunded,
    /// Cancelled before fulfillment.
    Void,
}

/// How a customer paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaymentMethod {
    /// Physical cash.
    Cash,
    /// A card terminal.
    Card,
    /// A QR payment.
    Qris,
    /// A bank transfer.
    Transfer,
    /// Anything else.
    Other,
}

/// The values needed to open an order.
#[derive(Clone, Debug)]
pub struct NewOrder {
    /// The outlet that sells the order.
    pub outlet_id: OutletId,
    /// The register that opens it.
    pub register_id: RegisterId,
    /// The shift that owns it.
    pub shift_id: ShiftId,
    /// Where it is served.
    pub channel: Channel,
    /// The three-letter currency code.
    pub currency: String,
    /// The customer contact, when known.
    pub customer_contact_id: Option<ContactId>,
    /// The loyalty member, when enrolled.
    pub member_id: Option<MemberId>,
    /// Free-form notes.
    pub notes: Option<String>,
}

impl NewOrder {
    /// A draft order at an outlet, register, and shift.
    pub fn new(
        outlet_id: OutletId,
        register_id: RegisterId,
        shift_id: ShiftId,
        channel: Channel,
        currency: impl Into<String>,
    ) -> Self {
        Self {
            outlet_id,
            register_id,
            shift_id,
            channel,
            currency: currency.into(),
            customer_contact_id: None,
            member_id: None,
            notes: None,
        }
    }

    /// Attach the customer contact.
    pub fn customer(mut self, contact_id: ContactId) -> Self {
        self.customer_contact_id = Some(contact_id);
        self
    }

    /// Attach the loyalty member.
    pub fn member(mut self, member_id: MemberId) -> Self {
        self.member_id = Some(member_id);
        self
    }

    /// Attach free-form notes.
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }
}

/// A line to add to a draft order.
#[derive(Clone, Debug)]
pub struct NewLine {
    /// The catalogue item sold.
    pub item_id: ItemId,
    /// The chosen variant, when any.
    pub variant_id: Option<VariantId>,
    /// How many units are sold.
    pub quantity: i64,
    /// The selected modifiers.
    pub modifier_ids: Vec<ModifierId>,
    /// Free-form notes.
    pub notes: Option<String>,
}

impl NewLine {
    /// `quantity` units of a catalogue item.
    pub fn new(item_id: ItemId, quantity: i64) -> Self {
        Self {
            item_id,
            variant_id: None,
            quantity,
            modifier_ids: Vec::new(),
            notes: None,
        }
    }

    /// Sell a specific variant.
    pub fn variant(mut self, variant_id: VariantId) -> Self {
        self.variant_id = Some(variant_id);
        self
    }

    /// Attach a modifier.
    pub fn modifier(mut self, modifier_id: ModifierId) -> Self {
        self.modifier_ids.push(modifier_id);
        self
    }

    /// Attach free-form notes.
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }
}

/// A payment to capture against a confirmed order.
#[derive(Clone, Debug)]
pub struct NewPayment {
    /// How the customer paid.
    pub method: PaymentMethod,
    /// The amount in minor units.
    pub amount: i64,
    /// The three-letter currency code.
    pub currency: String,
    /// An external reference.
    pub reference: Option<String>,
    /// A key that makes a retried payment idempotent.
    pub idempotency_key: Option<String>,
}

impl NewPayment {
    /// A payment of `amount` in `currency`.
    pub fn new(method: PaymentMethod, amount: i64, currency: impl Into<String>) -> Self {
        Self {
            method,
            amount,
            currency: currency.into(),
            reference: None,
            idempotency_key: None,
        }
    }

    /// Attach an external reference.
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    /// Attach an idempotency key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

/// A refund to post against an order.
#[derive(Clone, Debug)]
pub struct NewRefund {
    /// The lines to refund; `None` refunds every active line.
    pub lines: Option<Vec<LineId>>,
    /// The amount to give back; `None` uses the refunded lines' totals.
    pub amount: Option<i64>,
    /// How the money is returned; defaults to cash.
    pub method: Option<PaymentMethod>,
    /// Why the order was refunded.
    pub reason: String,
    /// The payment that is given back, when known.
    pub payment_id: Option<PaymentId>,
    /// A key that makes a retried refund idempotent.
    pub idempotency_key: Option<String>,
}

impl NewRefund {
    /// A full refund for `reason`.
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            lines: None,
            amount: None,
            method: None,
            reason: reason.into(),
            payment_id: None,
            idempotency_key: None,
        }
    }

    /// Refund only these lines.
    pub fn lines(mut self, lines: impl Into<Vec<LineId>>) -> Self {
        self.lines = Some(lines.into());
        self
    }

    /// Refund this amount.
    pub fn amount(mut self, amount: i64) -> Self {
        self.amount = Some(amount);
        self
    }

    /// Return the money through this method.
    pub fn method(mut self, method: PaymentMethod) -> Self {
        self.method = Some(method);
        self
    }

    /// Attach the payment that is given back.
    pub fn payment(mut self, payment_id: PaymentId) -> Self {
        self.payment_id = Some(payment_id);
        self
    }

    /// Attach an idempotency key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

/// A line on a sale request.
#[derive(Clone, Debug)]
pub struct SaleLine {
    /// The catalogue item sold.
    pub item_id: ItemId,
    /// The chosen variant, when any.
    pub variant_id: Option<VariantId>,
    /// How many units are sold.
    pub quantity: i64,
}

impl SaleLine {
    /// `quantity` units of a catalogue item.
    pub fn new(item_id: ItemId, quantity: i64) -> Self {
        Self {
            item_id,
            variant_id: None,
            quantity,
        }
    }
}

/// One request to open, pay, and optionally fulfill an order.
#[derive(Clone, Debug)]
pub struct SaleInput {
    /// The order to open.
    pub order: NewOrder,
    /// The lines to add before confirmation.
    pub lines: Vec<SaleLine>,
    /// The payment to capture.
    pub payment: NewPayment,
    /// Whether to fulfill the order after payment.
    pub fulfill: bool,
}

impl SaleInput {
    /// A sale with one line that is fulfilled after payment.
    pub fn new(order: NewOrder, line: SaleLine, payment: NewPayment) -> Self {
        Self {
            order,
            lines: vec![line],
            payment,
            fulfill: true,
        }
    }

    /// Add another line.
    pub fn line(mut self, line: SaleLine) -> Self {
        self.lines.push(line);
        self
    }

    /// Leave the paid order unfulfilled.
    pub fn without_fulfillment(mut self) -> Self {
        self.fulfill = false;
        self
    }
}

/// The order as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderView {
    /// The order identifier.
    pub id: OrderId,
    /// The stable order key.
    pub key: String,
    /// The outlet that sells it.
    pub outlet_id: OutletId,
    /// The register that opened it.
    pub register_id: RegisterId,
    /// The shift that owns it.
    pub shift_id: ShiftId,
    /// The current state.
    pub status: OrderStatus,
    /// Where it is served.
    pub channel: Channel,
    /// The three-letter currency code.
    pub currency: String,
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

/// One line as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineView {
    /// The line identifier.
    pub id: LineId,
    /// The order that owns it.
    pub order_id: OrderId,
    /// The catalogue item sold.
    pub item_id: ItemId,
    /// The chosen variant, when any.
    pub variant_id: Option<VariantId>,
    /// How many units were sold.
    pub quantity: i64,
    /// The base price per unit in minor units.
    pub unit_price: i64,
    /// The amount the line contributes to the grand total.
    pub line_total: i64,
}

/// A captured payment as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaymentView {
    /// The payment identifier.
    pub id: PaymentId,
    /// The order it pays.
    pub order_id: OrderId,
    /// How the customer paid.
    pub method: PaymentMethod,
    /// The amount in minor units.
    pub amount: i64,
    /// The three-letter currency code.
    pub currency: String,
    /// An external reference.
    pub reference: Option<String>,
}

/// A posted refund as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefundView {
    /// The refund identifier.
    pub id: RefundId,
    /// The order it refunds.
    pub order_id: OrderId,
    /// The amount in minor units.
    pub amount: i64,
    /// Why the order was refunded.
    pub reason: String,
}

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

/// One kitchen fulfillment written for an order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FulfillmentLineView {
    /// The fulfillment identifier.
    pub id: i64,
    /// The stable fulfillment key.
    pub key: String,
    /// The order line it fulfills.
    pub order_line_id: LineId,
    /// The recipe version it used.
    pub recipe_id: RecipeId,
    /// How many recipe outputs were consumed.
    pub quantity: i64,
}

/// The order after fulfillment and the kitchen records it wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FulfillmentView {
    /// The fulfilled order.
    pub order: OrderView,
    /// The kitchen fulfillments for prepared lines.
    pub fulfillments: Vec<FulfillmentLineView>,
}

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
