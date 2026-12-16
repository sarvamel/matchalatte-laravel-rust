//! The reporting surface: read models and immutable snapshots.

use laravel::db::{self, Transaction};
use laravel::model::create;

use crate::engine::convert::db_error;
use crate::engine::orders::Orders;
use crate::models::ReportSnapshot;
use crate::structs::{
    CafeError, CafeResult, NewReportSnapshot, OrderStatus, ReportKind, ReportSnapshotId, ReportSnapshotView,
    SalesSummaryView,
};

/// Cross-domain read models at the contract boundary.
#[derive(Clone, Debug)]
pub struct Reports {
    orders: Orders,
}

impl Reports {
    pub(crate) fn new(orders: Orders) -> Self {
        Self { orders }
    }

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

    /// Writes an immutable snapshot of the sales totals for a period.
    ///
    /// The totals come from the orders the shifts own. Writing the same key
    /// twice returns the first snapshot instead of adding a second one.
    pub async fn snapshot(&self, input: NewReportSnapshot) -> CafeResult<ReportSnapshotView> {
        if let Some(existing) = ReportSnapshot::query()
            .filter(ReportSnapshot::key.eq(input.key.as_str()))
            .first()
            .await
            .map_err(db_error)?
        {
            return snapshot_view(&existing);
        }

        let mut summary = SalesSummaryView::default();
        let mut read_shifts = std::collections::HashSet::with_capacity(input.shift_ids.len());

        for shift_id in &input.shift_ids {
            if !read_shifts.insert(shift_id.get()) {
                continue;
            }

            for order in self.orders.for_shift(*shift_id).await? {
                if matches!(order.status, OrderStatus::Draft | OrderStatus::Void) {
                    continue;
                }

                summary.order_count += 1;
                summary.grand_total += order.grand_total;
                summary.paid_total += order.paid_total;
                summary.change_total += order.change_total;
            }
        }

        let key = input.key.clone();
        let report = input.report.as_str().to_owned();
        let outlet_key = input.outlet_key.clone();

        let outcome: laravel::Result<ReportSnapshot> = db::transaction(async |_tx: &mut Transaction<'_>| {
            let row = create!(ReportSnapshot {
                key,
                report,
                outlet_key,
                period_start: input.period_start,
                period_end: input.period_end,
                order_count: summary.order_count as i64,
                grand_total: summary.grand_total,
                paid_total: summary.paid_total,
                change_total: summary.change_total,
                created_at: laravel::now(),
            })
            .await?;

            Ok(row)
        })
        .await;

        let row = outcome.map_err(|error| {
            error
                .downcast_ref::<CafeError>()
                .cloned()
                .unwrap_or_else(|| db_error(error))
        })?;

        snapshot_view(&row)
    }
}

fn snapshot_view(row: &ReportSnapshot) -> CafeResult<ReportSnapshotView> {
    Ok(ReportSnapshotView {
        id: ReportSnapshotId::new(row.id),
        key: row.key.clone(),
        report: report_kind(&row.report)?,
        outlet_key: row.outlet_key.clone(),
        order_count: row.order_count,
        grand_total: row.grand_total,
        paid_total: row.paid_total,
        change_total: row.change_total,
        created_at: row.created_at.to_string(),
    })
}

fn report_kind(value: &str) -> CafeResult<ReportKind> {
    match value {
        "sales" => Ok(ReportKind::Sales),
        other => Err(CafeError::Rejected {
            message: format!("unknown report kind `{other}`"),
        }),
    }
}
