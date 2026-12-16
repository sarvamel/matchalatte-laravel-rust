//! Sales summary aggregation over explicit orders.

use super::Reports;
use crate::structs::{CafeResult, SalesSummaryView};

impl Reports {
    /// Aggregates the money totals of several orders.
    ///
    /// Missing orders are skipped so a report can tolerate a caller that passes
    /// a stale identifier.
    pub async fn sales_summary(&self, orders: &[crate::structs::OrderId]) -> CafeResult<SalesSummaryView> {
        let mut summary = SalesSummaryView::default();

        for order_id in orders {
            let Some(order) = self.orders.find(*order_id).await? else {
                continue;
            };

            summary.order_count += 1;
            summary.grand_total += order.grand_total;
            summary.paid_total += order.paid_total;
            summary.change_total += order.change_total;
        }

        Ok(summary)
    }
}
