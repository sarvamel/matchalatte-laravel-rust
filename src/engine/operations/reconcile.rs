//! Reconciliation runs and their immutable findings.

use jambubiji_laravel::Ledger;
use laravel::db::{self, Transaction};
use laravel::model::create;
use lecibangkok_laravel::OrderStatus;
use nanasmadu_laravel::{Catalog, ItemId as CatalogItemId};

use super::{Operations, resolve};
use crate::engine::convert::{catalog_error, db_error, ledger_error, order_error};
use crate::events::ReconciliationCompleted;
use crate::models::{Reconciliation, ReconciliationFinding};
use crate::structs::{
    CafeResult, NewReconciliation, ReconciliationFindingView, ReconciliationId, ReconciliationStatus,
    ReconciliationView,
};

impl Operations {
    /// Compares orders, catalogue items, and ledger balances for a period.
    ///
    /// A run is immutable: its findings are written with the row, and calling
    /// the method again with the same key returns the stored run without reading
    /// the owners again. It reports a payment total that does not match the
    /// grand total, a sold item the catalogue does not know, and a stocked item
    /// with no ledger account at the outlet.
    pub async fn reconcile(&self, input: NewReconciliation) -> CafeResult<ReconciliationView> {
        if let Some(existing) = Reconciliation::query()
            .filter(Reconciliation::key.eq(input.key.as_str()))
            .first()
            .await
            .map_err(db_error)?
        {
            let findings = reconciliation_findings(existing.id).await?;

            return Ok(reconciliation_view(&existing, findings));
        }

        let findings: Vec<ReconciliationFindingView> = collect_findings(self, &input).await?;
        let status = if findings.is_empty() {
            ReconciliationStatus::Balanced
        } else {
            ReconciliationStatus::Findings
        };

        let finding_count = findings.len() as i64;
        let key = input.key.clone();

        let outcome: laravel::Result<Reconciliation> = db::transaction(async |_tx: &mut Transaction<'_>| {
            let row = create!(Reconciliation {
                key,
                outlet_key: input.outlet_key.clone(),
                period_start: input.period_start,
                period_end: input.period_end,
                sources: "order,ledger,catalog".to_owned(),
                finding_count,
                status: status_str(status).to_owned(),
                ..
            })
            .await?;

            for finding in &findings {
                create!(ReconciliationFinding {
                    reconciliation_id: row.id,
                    kind: finding.kind.clone(),
                    reference: finding.reference.clone(),
                    ..
                })
                .await?;
            }

            Ok(row)
        })
        .await;

        let row = resolve(outcome)?;
        let view = reconciliation_view(&row, findings);

        ReconciliationCompleted {
            reconciliation: view.clone(),
        }
        .dispatch()
        .await
        .map_err(db_error)?;

        Ok(view)
    }
}

async fn collect_findings(
    operations: &Operations,
    input: &NewReconciliation,
) -> CafeResult<Vec<ReconciliationFindingView>> {
    let mut findings = Vec::new();
    let location = format!("outlet:{}", input.outlet_key);
    let mut read_shifts = std::collections::HashSet::with_capacity(input.shift_ids.len());

    for shift_id in &input.shift_ids {
        if !read_shifts.insert(shift_id.get()) {
            continue;
        }

        let orders = operations
            .cashier
            .orders_for_shift(shift_id.get())
            .await
            .map_err(order_error)?;

        for order in orders {
            if matches!(order.status, OrderStatus::Draft | OrderStatus::Void) {
                continue;
            }

            if order.paid_total != order.grand_total {
                findings.push(ReconciliationFindingView {
                    kind: "payment_mismatch".to_owned(),
                    reference: format!("order:{}", order.id),
                });
            }

            let lines = operations.cashier.order_lines(order.id).await.map_err(order_error)?;

            for line in lines {
                let item = Catalog::new()
                    .find_item_by_id(CatalogItemId::new(line.product_item_id))
                    .await
                    .map_err(catalog_error)?;

                let Some(item) = item else {
                    findings.push(ReconciliationFindingView {
                        kind: "missing_item".to_owned(),
                        reference: format!("order:{}:line:{}", order.id, line.id),
                    });

                    continue;
                };

                let Some(ledger_key) = item.ledger_key else {
                    continue;
                };

                let balance = Ledger::new()
                    .balance(&ledger_key, &location)
                    .await
                    .map_err(ledger_error)?;

                if balance.is_none() {
                    findings.push(ReconciliationFindingView {
                        kind: "missing_ledger_account".to_owned(),
                        reference: format!("order:{}:line:{}", order.id, line.id),
                    });
                }
            }
        }
    }

    Ok(findings)
}

fn reconciliation_view(row: &Reconciliation, findings: Vec<ReconciliationFindingView>) -> ReconciliationView {
    ReconciliationView {
        id: ReconciliationId::new(row.id),
        key: row.key.clone(),
        outlet_key: row.outlet_key.clone(),
        status: status_from(&row.status),
        finding_count: row.finding_count,
        findings,
    }
}

async fn reconciliation_findings(reconciliation_id: i64) -> CafeResult<Vec<ReconciliationFindingView>> {
    ReconciliationFinding::query()
        .filter(ReconciliationFinding::reconciliation_id.eq(reconciliation_id))
        .order_by(ReconciliationFinding::id)
        .get()
        .await
        .map_err(db_error)
        .map(|rows| {
            rows.into_iter()
                .map(|row| ReconciliationFindingView {
                    kind: row.kind,
                    reference: row.reference,
                })
                .collect()
        })
}

fn status_str(value: ReconciliationStatus) -> &'static str {
    match value {
        ReconciliationStatus::Balanced => "balanced",
        ReconciliationStatus::Findings => "findings",
    }
}

fn status_from(value: &str) -> ReconciliationStatus {
    if value == "findings" {
        ReconciliationStatus::Findings
    } else {
        ReconciliationStatus::Balanced
    }
}
