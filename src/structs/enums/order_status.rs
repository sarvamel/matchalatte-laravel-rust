//! The state of an order.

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
