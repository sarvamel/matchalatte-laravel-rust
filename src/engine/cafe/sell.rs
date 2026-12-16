//! The composed cross-domain sale: open, pay, and optionally fulfill in one call.

use super::Cafe;
use crate::structs::{CafeResult, NewLine, OrderView, SaleInput, SaleResult};

impl Cafe {
    /// Opens, pays, and optionally fulfills an order.
    ///
    /// Each step calls [`Orders`](crate::engine::Orders), which calls the cashier. `Cafe` writes no
    /// order state itself.
    pub async fn sell(&self, input: SaleInput) -> CafeResult<SaleResult> {
        let orders = self.orders();
        let opened = orders.open(input.order).await?;

        for line in input.lines {
            let mut new_line = NewLine::new(line.item_id, line.quantity);
            new_line.variant_id = line.variant_id;

            orders.add_line(opened.id, new_line).await?;
        }

        let confirm_key = format!("matchalatte:order:{}:confirm", opened.id.get());
        orders.confirm(opened.id, &confirm_key).await?;

        let payment = orders.pay(opened.id, input.payment).await?;
        let mut order: OrderView = orders.get(opened.id).await?;

        let fulfillment = if input.fulfill {
            let fulfill_key = format!("matchalatte:order:{}:fulfill", opened.id.get());
            let fulfilled = orders.fulfill(opened.id, &fulfill_key).await?;
            order = fulfilled.order.clone();
            Some(fulfilled)
        } else {
            None
        };

        Ok(SaleResult {
            order,
            payments: vec![payment],
            fulfillment,
        })
    }
}
