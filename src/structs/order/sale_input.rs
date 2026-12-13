//! One request to open, pay, and optionally fulfill an order.

use super::new_order::NewOrder;
use super::new_payment::NewPayment;
use super::sale_line::SaleLine;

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
