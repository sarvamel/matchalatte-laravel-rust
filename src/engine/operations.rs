//! Cross-domain operational tasks: day close, stocktake, reconciliation, and
//! onboarding.
//!
//! Each task reads the packages that own the records and writes only state that
//! has no owner below `matchalatte`. Owner writes go through the owner service;
//! no table is updated directly.

use laravel::db::{self, Transaction};
use laravel::model::{create, update};
use laravel::time::Timestamp;

use jambubiji_laravel::{ApplyStock, Ledger};
use jeruknipis_laravel::{NewOutlet, NewRegister, Outlets as OutletService};
use lecibangkok_laravel::{
    Cashier, OrderStatus as CashierStatus, PaymentMethod as CashierMethod, PaymentStatus, RefundStatus,
};
use nanasmadu_laravel::{Catalog, ItemId as CatalogItemId};

use crate::api::{
    CafeError, CafeResult, DayCloseView, ItemId, NewDayClose, NewOnboarding, NewReconciliation, NewStocktake,
    OnboardingStatus, OnboardingView, ReconciliationFindingView, ReconciliationStatus, ReconciliationView,
    StocktakeCount, StocktakeLineView, StocktakeStatus, StocktakeView,
};
use crate::engine::convert::{catalog_error, db_error, ledger_error, order_error, outlet_error};
use crate::models::{DayClose, OnboardingRun, Reconciliation, ReconciliationFinding, Stocktake, StocktakeLine};

/// The operational use cases at the contract boundary.
#[derive(Clone, Debug)]
pub struct Operations {
    cashier: Cashier,
}

impl Operations {
    pub(crate) fn new(cashier: Cashier) -> Self {
        Self { cashier }
    }

    /// Closes one business day and records its totals.
    ///
    /// The order and payment totals come from the orders the shifts own. A
    /// close is idempotent by key; a second close for the same outlet and date
    /// under a different key is rejected.
    pub async fn close_day(&self, input: NewDayClose) -> CafeResult<DayCloseView> {
        if let Some(existing) = DayClose::query()
            .filter(DayClose::key.eq(input.key.as_str()))
            .first()
            .await
            .map_err(db_error)?
        {
            return Ok(day_close_view(&existing));
        }

        if input.business_date.len() != 10 {
            return Err(CafeError::InvalidInput {
                field: "business_date",
                message: "expected YYYY-MM-DD".to_owned(),
            });
        }

        let taken = DayClose::query()
            .filter(DayClose::outlet_key.eq(input.outlet_key.as_str()))
            .filter(DayClose::business_date.eq(input.business_date.as_str()))
            .exists()
            .await
            .map_err(db_error)?;

        if taken {
            return Err(CafeError::Conflict {
                message: format!("outlet `{}` already closed {}", input.outlet_key, input.business_date),
            });
        }

        let mut totals = DayTotals::default();
        let mut counted_shifts = std::collections::HashSet::with_capacity(input.shift_ids.len());

        for shift_id in &input.shift_ids {
            if !counted_shifts.insert(shift_id.get()) {
                continue;
            }

            let orders = self
                .cashier
                .orders_for_shift(shift_id.get())
                .await
                .map_err(order_error)?;

            for order in orders {
                if matches!(order.status, CashierStatus::Draft | CashierStatus::Void) {
                    continue;
                }

                totals.order_count += 1;
                totals.sales_total += order.grand_total;

                let payments = self.cashier.payments(order.id).await.map_err(order_error)?;
                let refunds = self.cashier.refunds(order.id).await.map_err(order_error)?;

                for payment in &payments {
                    if payment.status != PaymentStatus::Void {
                        totals.payments_total += payment.amount;
                    }
                    if payment.status == PaymentStatus::Captured && payment.method == CashierMethod::Cash {
                        totals.expected_cash += payment.amount;
                    }
                }

                for refund in &refunds {
                    if refund.status != RefundStatus::Done {
                        continue;
                    }

                    totals.refund_total += refund.amount;

                    let cash_refund = refund.payment_id.is_some_and(|payment_id| {
                        payments
                            .iter()
                            .any(|payment| payment.id == payment_id && payment.method == CashierMethod::Cash)
                    });

                    if cash_refund {
                        totals.expected_cash -= refund.amount;
                    }
                }
            }
        }

        let closed_at: Timestamp = laravel::now().into();
        let difference = input.counted_cash - totals.expected_cash;
        let key = input.key.clone();

        let outcome: laravel::Result<DayClose> = db::transaction(async |_tx: &mut Transaction<'_>| {
            let row = create!(DayClose {
                key,
                outlet_key: input.outlet_key.clone(),
                business_date: input.business_date.clone(),
                order_count: totals.order_count,
                sales_total: totals.sales_total,
                payments_total: totals.payments_total,
                refund_total: totals.refund_total,
                expected_cash: totals.expected_cash,
                counted_cash: input.counted_cash,
                difference,
                status: "closed".to_owned(),
                closed_at,
                ..
            })
            .await?;

            Ok(row)
        })
        .await;

        resolve(outcome).map(|row| day_close_view(&row))
    }

    /// Opens a stocktake session and records the expected quantity per item.
    ///
    /// Only one session may be open at an outlet. Expected quantities come from
    /// the ledger owner; nothing is posted until the session closes.
    pub async fn open_stocktake(&self, input: NewStocktake) -> CafeResult<StocktakeView> {
        if let Some(existing) = Stocktake::query()
            .filter(Stocktake::key.eq(input.key.as_str()))
            .first()
            .await
            .map_err(db_error)?
        {
            let lines = stocktake_lines(existing.id).await?;

            return Ok(stocktake_view(&existing, lines));
        }

        if input.counts.is_empty() {
            return Err(CafeError::InvalidInput {
                field: "counts",
                message: "a stocktake needs at least one item".to_owned(),
            });
        }

        let mut seen = std::collections::HashSet::with_capacity(input.counts.len());

        for count in &input.counts {
            if !seen.insert(count.item_id.get()) {
                return Err(CafeError::InvalidInput {
                    field: "counts",
                    message: format!("item {} appears more than once", count.item_id.get()),
                });
            }
        }

        let already_open = Stocktake::query()
            .filter(Stocktake::outlet_key.eq(input.outlet_key.as_str()))
            .filter(Stocktake::status.eq("open"))
            .exists()
            .await
            .map_err(db_error)?;

        if already_open {
            return Err(CafeError::Conflict {
                message: format!("outlet `{}` already has an open stocktake", input.outlet_key),
            });
        }

        let location = format!("outlet:{}", input.outlet_key);
        let mut counted = Vec::with_capacity(input.counts.len());

        for count in &input.counts {
            let expected = expected_quantity(count, &location).await?;
            counted.push((count, expected));
        }

        let opened_at: Timestamp = laravel::now().into();
        let key = input.key.clone();
        let outlet_key = input.outlet_key.clone();

        let outcome: laravel::Result<(Stocktake, Vec<StocktakeLine>)> =
            db::transaction(async |_tx: &mut Transaction<'_>| {
                let session = create!(Stocktake {
                    key,
                    outlet_key,
                    status: "open".to_owned(),
                    opened_at,
                    closed_at: None,
                    ..
                })
                .await?;

                let mut lines = Vec::with_capacity(counted.len());

                for (count, expected) in &counted {
                    let line = create!(StocktakeLine {
                        stocktake_id: session.id,
                        item_id: count.item_id.get(),
                        expected_quantity: *expected,
                        counted_quantity: count.counted_quantity,
                        difference: count.counted_quantity - *expected,
                        ..
                    })
                    .await?;

                    lines.push(line);
                }

                Ok((session, lines))
            })
            .await;

        resolve(outcome).map(|(session, lines)| stocktake_view(&session, lines))
    }

    /// Closes a stocktake session and posts every variance through the ledger.
    ///
    /// Closing an already closed session returns it unchanged, so a retried
    /// close does not post the variance twice.
    pub async fn close_stocktake(&self, stocktake_id: i64, idempotency_key: &str) -> CafeResult<StocktakeView> {
        let session = Stocktake::query()
            .filter(Stocktake::id.eq(stocktake_id))
            .first()
            .await
            .map_err(db_error)?
            .ok_or(CafeError::NotFound {
                entity: "stocktake",
                id: stocktake_id,
            })?;

        let lines = stocktake_lines(session.id).await?;

        if session.status == "closed" {
            return Ok(stocktake_view(&session, lines));
        }

        let location = format!("outlet:{}", session.outlet_key);
        let mut adjustments = Vec::new();

        for line in &lines {
            if line.difference == 0 {
                continue;
            }

            let item_id = ItemId::new(line.item_id);
            let ledger_key = ledger_key(item_id).await?;

            adjustments.push((line, ledger_key));
        }

        let closed_at: Timestamp = laravel::now().into();
        let session_id = session.id;
        let key = idempotency_key.to_owned();

        let outcome: laravel::Result<()> = db::transaction(async |_tx: &mut Transaction<'_>| {
            for (line, item) in &adjustments {
                Ledger::new()
                    .apply(
                        ApplyStock::new(item, &location, line.difference, "stocktake")
                            .idempotency_key(format!("matchalatte:stocktake:{session_id}:line:{key}:{}", line.id)),
                    )
                    .await?;
            }

            update!(Stocktake::query().filter(Stocktake::id.eq(session_id)) {
                status: "closed".to_owned(),
                closed_at: Some(closed_at),
            })
            .await?;

            Ok(())
        })
        .await;

        resolve(outcome)?;

        let session = Stocktake::query()
            .filter(Stocktake::id.eq(stocktake_id))
            .first()
            .await
            .map_err(db_error)?
            .ok_or(CafeError::NotFound {
                entity: "stocktake",
                id: stocktake_id,
            })?;

        Ok(stocktake_view(&session, lines))
    }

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

        let mut findings = Vec::new();
        let location = format!("outlet:{}", input.outlet_key);
        let mut read_shifts = std::collections::HashSet::with_capacity(input.shift_ids.len());

        for shift_id in &input.shift_ids {
            if !read_shifts.insert(shift_id.get()) {
                continue;
            }

            let orders = self
                .cashier
                .orders_for_shift(shift_id.get())
                .await
                .map_err(order_error)?;

            for order in orders {
                if matches!(order.status, CashierStatus::Draft | CashierStatus::Void) {
                    continue;
                }

                if order.paid_total != order.grand_total {
                    findings.push(ReconciliationFindingView {
                        kind: "payment_mismatch".to_owned(),
                        reference: format!("order:{}", order.id),
                    });
                }

                let lines = self.cashier.order_lines(order.id).await.map_err(order_error)?;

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
                status: reconciliation_status(status).to_owned(),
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

        Ok(reconciliation_view(&row, findings))
    }

    /// Creates an outlet and its first register, then records the run.
    ///
    /// Onboarding is idempotent by key. A second run for the same outlet under a
    /// different key is rejected, so an outlet is not created twice.
    pub async fn onboard_outlet(&self, input: NewOnboarding) -> CafeResult<OnboardingView> {
        if let Some(existing) = OnboardingRun::query()
            .filter(OnboardingRun::key.eq(input.key.as_str()))
            .first()
            .await
            .map_err(db_error)?
        {
            return onboarding_view(&existing);
        }

        let taken = OnboardingRun::query()
            .filter(OnboardingRun::outlet_key.eq(input.outlet_key.as_str()))
            .exists()
            .await
            .map_err(db_error)?;

        if taken {
            return Err(CafeError::Conflict {
                message: format!("outlet `{}` was already onboarded", input.outlet_key),
            });
        }

        let outlets = OutletService::new();
        let started_at: Timestamp = laravel::now().into();

        let mut outlet = NewOutlet::new(
            input.outlet_key.clone(),
            input.outlet_name.clone(),
            input.timezone.clone(),
            input.currency.clone(),
        );
        outlet.tax_rate_bps = input.tax_rate_bps;
        outlet.service_charge_bps = input.service_charge_bps;

        let outlet = outlets.create(outlet).await.map_err(outlet_error)?;
        let register = outlets
            .open_register(
                outlet.id,
                NewRegister::new(input.register_key.clone(), input.register_name.clone()),
            )
            .await
            .map_err(outlet_error)?;

        let key = input.key.clone();
        let outlet_key = input.outlet_key.clone();
        let outcome: laravel::Result<OnboardingRun> = db::transaction(async |_tx: &mut Transaction<'_>| {
            let row = create!(OnboardingRun {
                key,
                outlet_key,
                outlet_id: Some(outlet.id),
                register_id: Some(register.id),
                step: "register".to_owned(),
                status: "completed".to_owned(),
                outcome: Some(format!("outlet {} with register {}", outlet.id, register.id)),
                started_at,
                finished_at: Some(laravel::now()),
                ..
            })
            .await?;

            Ok(row)
        })
        .await;

        resolve(outcome).and_then(|row| onboarding_view(&row))
    }
}

#[derive(Default)]
struct DayTotals {
    order_count: i64,
    sales_total: i64,
    payments_total: i64,
    refund_total: i64,
    expected_cash: i64,
}

async fn expected_quantity(count: &StocktakeCount, location: &str) -> CafeResult<i64> {
    if count.counted_quantity < 0 {
        return Err(CafeError::InvalidInput {
            field: "counted_quantity",
            message: format!("item {} was counted below zero", count.item_id.get()),
        });
    }

    let ledger_key = ledger_key(count.item_id).await?;

    let balance = Ledger::new()
        .balance(&ledger_key, location)
        .await
        .map_err(ledger_error)?;

    Ok(balance.map_or(0, |balance| balance.quantity))
}

async fn ledger_key(item_id: ItemId) -> CafeResult<String> {
    let item = Catalog::new()
        .find_item_by_id(CatalogItemId::new(item_id.get()))
        .await
        .map_err(catalog_error)?
        .ok_or(CafeError::NotFound {
            entity: "item",
            id: item_id.get(),
        })?;

    item.ledger_key.ok_or(CafeError::Unavailable {
        message: format!("item {} holds no stock", item_id.get()),
    })
}

async fn stocktake_lines(stocktake_id: i64) -> CafeResult<Vec<StocktakeLine>> {
    StocktakeLine::query()
        .filter(StocktakeLine::stocktake_id.eq(stocktake_id))
        .order_by(StocktakeLine::id)
        .get()
        .await
        .map_err(db_error)
}

fn day_close_view(row: &DayClose) -> DayCloseView {
    DayCloseView {
        id: row.id,
        key: row.key.clone(),
        outlet_key: row.outlet_key.clone(),
        business_date: row.business_date.clone(),
        order_count: row.order_count,
        sales_total: row.sales_total,
        payments_total: row.payments_total,
        refund_total: row.refund_total,
        expected_cash: row.expected_cash,
        counted_cash: row.counted_cash,
        difference: row.difference,
        closed_at: row.closed_at.to_string(),
    }
}

fn stocktake_status(value: &str) -> StocktakeStatus {
    if value == "closed" {
        StocktakeStatus::Closed
    } else {
        StocktakeStatus::Open
    }
}

fn stocktake_view(session: &Stocktake, lines: Vec<StocktakeLine>) -> StocktakeView {
    StocktakeView {
        id: session.id,
        key: session.key.clone(),
        outlet_key: session.outlet_key.clone(),
        status: stocktake_status(&session.status),
        lines: lines
            .into_iter()
            .map(|line| StocktakeLineView {
                id: line.id,
                item_id: ItemId::new(line.item_id),
                expected_quantity: line.expected_quantity,
                counted_quantity: line.counted_quantity,
                difference: line.difference,
            })
            .collect(),
    }
}

fn reconciliation_status(value: ReconciliationStatus) -> &'static str {
    match value {
        ReconciliationStatus::Balanced => "balanced",
        ReconciliationStatus::Findings => "findings",
    }
}

fn reconciliation_status_from(value: &str) -> ReconciliationStatus {
    if value == "findings" {
        ReconciliationStatus::Findings
    } else {
        ReconciliationStatus::Balanced
    }
}

fn reconciliation_view(row: &Reconciliation, findings: Vec<ReconciliationFindingView>) -> ReconciliationView {
    ReconciliationView {
        id: row.id,
        key: row.key.clone(),
        outlet_key: row.outlet_key.clone(),
        status: reconciliation_status_from(&row.status),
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

fn onboarding_view(row: &OnboardingRun) -> CafeResult<OnboardingView> {
    Ok(OnboardingView {
        id: row.id,
        key: row.key.clone(),
        outlet_key: row.outlet_key.clone(),
        outlet_id: row
            .outlet_id
            .ok_or(CafeError::Backend {
                operation: "onboarding",
                message: "run has no outlet".to_owned(),
            })?
            .into(),
        register_id: row
            .register_id
            .ok_or(CafeError::Backend {
                operation: "onboarding",
                message: "run has no register".to_owned(),
            })?
            .into(),
        status: OnboardingStatus::Completed,
    })
}

fn resolve<T>(outcome: laravel::Result<T>) -> CafeResult<T> {
    outcome.map_err(|error| {
        error
            .downcast_ref::<CafeError>()
            .cloned()
            .unwrap_or_else(|| db_error(error))
    })
}
