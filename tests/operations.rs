//! End-to-end tests for the cross-domain operational tasks.

pub mod common;

use laravel::Application;
use laravel::event;

use jambubiji_laravel::Ledger;
use matchalatte_laravel::{
    Cafe, CafeError, Channel, DayClosed, ItemId, NewDayClose, NewLine, NewOnboarding, NewOrder, NewPayment,
    NewReconciliation, NewReportSnapshot, NewStocktake, OnboardingCompleted, OrderStatus, OutletId, PaymentMethod,
    ReconciliationCompleted, ReconciliationStatus, RegisterId, ReportSnapshotWritten, ShiftId, StocktakeClosed,
    StocktakeStatus,
};

fn cafe() -> Cafe {
    Cafe::new()
}

async fn paid_order(sale: &common::Sale, item: i64, quantity: i64, amount: i64) -> matchalatte_laravel::OrderView {
    let order = cafe()
        .orders()
        .open(NewOrder::new(
            OutletId::new(sale.outlet_id),
            RegisterId::new(sale.register_id),
            ShiftId::new(sale.shift_id),
            Channel::DineIn,
            "IDR",
        ))
        .await
        .expect("open");

    cafe()
        .orders()
        .add_line(order.id, NewLine::new(ItemId::new(item), quantity))
        .await
        .expect("line");
    cafe()
        .orders()
        .confirm(order.id, "order:confirm")
        .await
        .expect("confirm");
    cafe()
        .orders()
        .pay(order.id, NewPayment::new(PaymentMethod::Cash, amount, "IDR"))
        .await
        .expect("pay");

    cafe().orders().get(order.id).await.expect("order")
}

#[laravel::test(app = common::create)]
async fn closes_a_day_once(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    let order = paid_order(&sale, item, 2, 20_000).await;
    assert_eq!(order.status, OrderStatus::Paid);

    let input =
        NewDayClose::new("close-1", &sale.outlet_key, "2026-12-12", [ShiftId::new(sale.shift_id)]).counted_cash(20_000);
    let first = cafe().operations().close_day(input.clone()).await?;

    assert_eq!(first.order_count, 1);
    assert_eq!(first.sales_total, 20_000);
    assert_eq!(first.expected_cash, 20_000);
    assert_eq!(first.difference, 0);
    assert!(!first.closed_at.is_empty());

    let second = cafe().operations().close_day(input).await?;
    assert_eq!(first.id, second.id);

    let duplicate = NewDayClose::new("close-2", &sale.outlet_key, "2026-12-12", [ShiftId::new(sale.shift_id)]);
    let error = cafe().operations().close_day(duplicate).await.unwrap_err();
    assert!(matches!(error, CafeError::Conflict { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn stocktake_posts_its_variance_once(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 10).await;

    let session = cafe()
        .operations()
        .open_stocktake(NewStocktake::new("count-1", &sale.outlet_key).count(ItemId::new(item), 7))
        .await?;

    assert_eq!(session.status, StocktakeStatus::Open);
    assert_eq!(session.lines.len(), 1);
    assert_eq!(session.lines[0].expected_quantity, 10);
    assert_eq!(session.lines[0].difference, -3);

    let closed = cafe().operations().close_stocktake(session.id, "count-1:close").await?;
    assert_eq!(closed.status, StocktakeStatus::Closed);

    let location = format!("outlet:{}", sale.outlet_key);
    let balance = Ledger::new().balance(&ledger_key, &location).await?.expect("balance");
    assert_eq!(balance.quantity, 7);

    // A retried close returns the session without posting the difference again.
    let again = cafe().operations().close_stocktake(session.id, "count-1:close").await?;
    assert_eq!(again.id, closed.id);

    let balance = Ledger::new().balance(&ledger_key, &location).await?.expect("balance");
    assert_eq!(balance.quantity, 7);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_second_close_key_does_not_post_again(_app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 10).await;

    let session = cafe()
        .operations()
        .open_stocktake(NewStocktake::new("count-1", &sale.outlet_key).count(ItemId::new(item), 7))
        .await?;

    let closed = cafe().operations().close_stocktake(session.id, "count-1:close").await?;
    let again = cafe().operations().close_stocktake(session.id, "count-2:close").await?;

    assert_eq!(again.id, closed.id);
    assert_eq!(again.status, StocktakeStatus::Closed);
    events.assert_dispatched_times::<StocktakeClosed>(1);

    let location = format!("outlet:{}", sale.outlet_key);
    let balance = Ledger::new().balance(&ledger_key, &location).await?.expect("balance");
    assert_eq!(balance.quantity, 7);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn parallel_closes_post_the_variance_once(_app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 10).await;

    let session = cafe()
        .operations()
        .open_stocktake(NewStocktake::new("count-1", &sale.outlet_key).count(ItemId::new(item), 7))
        .await?;

    let ops_a = cafe().operations();
    let ops_b = cafe().operations();
    let (first, second) = tokio::join!(
        ops_a.close_stocktake(session.id, "count-a:close"),
        ops_b.close_stocktake(session.id, "count-b:close"),
    );
    let first = first?;
    let second = second?;

    assert_eq!(first.id, second.id);
    assert_eq!(first.status, StocktakeStatus::Closed);
    assert_eq!(second.status, StocktakeStatus::Closed);
    events.assert_dispatched_times::<StocktakeClosed>(1);

    let location = format!("outlet:{}", sale.outlet_key);
    let balance = Ledger::new().balance(&ledger_key, &location).await?.expect("balance");
    assert_eq!(balance.quantity, 7);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn reconcile_reports_a_missing_ledger_account(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    paid_order(&sale, item, 1, 10_000).await;

    let now: laravel::time::Timestamp = laravel::now().into();
    let run = cafe()
        .operations()
        .reconcile(NewReconciliation::new(
            "reconcile-1",
            &sale.outlet_key,
            now,
            now,
            [ShiftId::new(sale.shift_id)],
        ))
        .await?;

    assert_eq!(run.status, ReconciliationStatus::Findings);
    assert_eq!(run.finding_count, 1);
    assert_eq!(run.findings[0].kind, "missing_ledger_account");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn reconcile_balances_when_stock_exists(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 5).await;
    paid_order(&sale, item, 1, 10_000).await;

    let now: laravel::time::Timestamp = laravel::now().into();
    let run = cafe()
        .operations()
        .reconcile(NewReconciliation::new(
            "reconcile-1",
            &sale.outlet_key,
            now,
            now,
            [ShiftId::new(sale.shift_id)],
        ))
        .await?;

    assert_eq!(run.status, ReconciliationStatus::Balanced);
    assert_eq!(run.finding_count, 0);
    assert!(run.findings.is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn writes_one_sales_snapshot_per_key(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    paid_order(&sale, item, 2, 20_000).await;

    let now: laravel::time::Timestamp = laravel::now().into();
    let input =
        NewReportSnapshot::sales("snapshot-1", now, now, [ShiftId::new(sale.shift_id)]).outlet(&sale.outlet_key);
    let first = cafe().reports().snapshot(input.clone()).await?;

    assert_eq!(first.order_count, 1);
    assert_eq!(first.grand_total, 20_000);
    assert_eq!(first.paid_total, 20_000);

    let second = cafe().reports().snapshot(input).await?;
    assert_eq!(first.id, second.id);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn onboards_an_outlet_once(_app: Application) -> laravel::Result<()> {
    let input =
        NewOnboarding::new("onboard-1", "outlet-b", "Outlet B", "Asia/Jakarta", "IDR", "front").tax_rate_bps(1_100);

    let run = cafe().operations().onboard_outlet(input.clone()).await?;
    assert!(run.outlet_id.get() > 0);
    assert!(run.register_id.get() > 0);

    let again = cafe().operations().onboard_outlet(input).await?;
    assert_eq!(run.id, again.id);

    let duplicate = NewOnboarding::new("onboard-2", "outlet-b", "Outlet B", "Asia/Jakarta", "IDR", "front");
    let error = cafe().operations().onboard_outlet(duplicate).await.unwrap_err();
    assert!(matches!(error, CafeError::Conflict { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_reconciliation_run_is_immutable_per_key(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    paid_order(&sale, item, 1, 10_000).await;

    let now: laravel::time::Timestamp = laravel::now().into();
    let input = NewReconciliation::new(
        "reconcile-once",
        &sale.outlet_key,
        now,
        now,
        [ShiftId::new(sale.shift_id)],
    );
    let first = cafe().operations().reconcile(input.clone()).await?;
    assert_eq!(first.finding_count, 1);
    assert_eq!(first.findings.len(), 1);

    // A later discrepancy must not change a run that already exists.
    paid_order(&sale, item, 1, 10_000).await;

    let second = cafe().operations().reconcile(input).await?;
    assert_eq!(second.id, first.id);
    assert_eq!(second.finding_count, first.finding_count);
    assert_eq!(second.findings, first.findings);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_stocktake_rejects_a_repeated_item(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;

    let input = NewStocktake::new("count-dup", &sale.outlet_key)
        .count(ItemId::new(item), 5)
        .count(ItemId::new(item), 6);

    let error = cafe().operations().open_stocktake(input).await.unwrap_err();
    assert!(matches!(error, CafeError::InvalidInput { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_day_close_reads_a_shift_once_even_when_it_repeats(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    paid_order(&sale, item, 1, 10_000).await;

    let shift = ShiftId::new(sale.shift_id);
    let close = cafe()
        .operations()
        .close_day(NewDayClose::new(
            "close-dup",
            &sale.outlet_key,
            "2026-12-12",
            [shift, shift],
        ))
        .await?;

    assert_eq!(close.order_count, 1);
    assert_eq!(close.sales_total, 10_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_reconciliation_reads_a_shift_once_even_when_it_repeats(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    paid_order(&sale, item, 1, 10_000).await;

    let now: laravel::time::Timestamp = laravel::now().into();
    let shift = ShiftId::new(sale.shift_id);
    let run = cafe()
        .operations()
        .reconcile(NewReconciliation::new(
            "reconcile-dup",
            &sale.outlet_key,
            now,
            now,
            [shift, shift],
        ))
        .await?;

    assert_eq!(run.finding_count, 1);
    assert_eq!(run.findings.len(), 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_snapshot_reads_a_shift_once_even_when_it_repeats(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    paid_order(&sale, item, 1, 10_000).await;

    let now: laravel::time::Timestamp = laravel::now().into();
    let shift = ShiftId::new(sale.shift_id);
    let snapshot = cafe()
        .reports()
        .snapshot(NewReportSnapshot::sales("snapshot-dup", now, now, [shift, shift]))
        .await?;

    assert_eq!(snapshot.order_count, 1);
    assert_eq!(snapshot.grand_total, 10_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn day_close_dispatches_day_closed_once(_app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    paid_order(&sale, item, 1, 10_000).await;

    let input =
        NewDayClose::new("close-1", &sale.outlet_key, "2026-12-12", [ShiftId::new(sale.shift_id)]).counted_cash(10_000);
    cafe().operations().close_day(input.clone()).await?;
    events.assert_dispatched_times::<DayClosed>(1);

    // An idempotent replay and a rejected duplicate dispatch nothing more.
    cafe().operations().close_day(input).await?;
    let duplicate = NewDayClose::new("close-2", &sale.outlet_key, "2026-12-12", [ShiftId::new(sale.shift_id)]);
    assert!(cafe().operations().close_day(duplicate).await.is_err());
    events.assert_dispatched_times::<DayClosed>(1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn stocktake_close_dispatches_stocktake_closed_once(_app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 10).await;

    let session = cafe()
        .operations()
        .open_stocktake(NewStocktake::new("count-1", &sale.outlet_key).count(ItemId::new(item), 7))
        .await?;
    events.assert_not_dispatched::<StocktakeClosed>();

    cafe().operations().close_stocktake(session.id, "count-1:close").await?;
    events.assert_dispatched_times::<StocktakeClosed>(1);

    cafe().operations().close_stocktake(session.id, "count-1:close").await?;
    events.assert_dispatched_times::<StocktakeClosed>(1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn reconcile_dispatches_reconciliation_completed_once(_app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    paid_order(&sale, item, 1, 10_000).await;

    let now: laravel::time::Timestamp = laravel::now().into();
    let input = NewReconciliation::new("recon-1", &sale.outlet_key, now, now, [ShiftId::new(sale.shift_id)]);
    cafe().operations().reconcile(input.clone()).await?;
    events.assert_dispatched_times::<ReconciliationCompleted>(1);

    cafe().operations().reconcile(input).await?;
    events.assert_dispatched_times::<ReconciliationCompleted>(1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn snapshot_dispatches_report_snapshot_written_once(_app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    paid_order(&sale, item, 1, 10_000).await;

    let now: laravel::time::Timestamp = laravel::now().into();
    let input =
        NewReportSnapshot::sales("snapshot-1", now, now, [ShiftId::new(sale.shift_id)]).outlet(&sale.outlet_key);
    cafe().reports().snapshot(input.clone()).await?;
    events.assert_dispatched_times::<ReportSnapshotWritten>(1);

    cafe().reports().snapshot(input).await?;
    events.assert_dispatched_times::<ReportSnapshotWritten>(1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn onboard_dispatches_onboarding_completed_once(_app: Application) -> laravel::Result<()> {
    let events = event::fake();

    let input = NewOnboarding::new("onboard-1", "outlet-b", "Outlet B", "Asia/Jakarta", "IDR", "front");
    cafe().operations().onboard_outlet(input.clone()).await?;
    events.assert_dispatched_times::<OnboardingCompleted>(1);

    cafe().operations().onboard_outlet(input).await?;
    events.assert_dispatched_times::<OnboardingCompleted>(1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_database_allows_one_open_stocktake_per_outlet(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 10).await;

    let first = cafe()
        .operations()
        .open_stocktake(NewStocktake::new("count-1", &sale.outlet_key).count(ItemId::new(item), 10))
        .await?;

    // A second open under a new key is a conflict while the first is open.
    let second_input = NewStocktake::new("count-2", &sale.outlet_key).count(ItemId::new(item), 10);
    let error = cafe().operations().open_stocktake(second_input).await.unwrap_err();
    assert!(matches!(error, CafeError::Conflict { .. }), "second open: {error:?}");

    // Closing the first session frees the outlet; closed rows coexist.
    cafe().operations().close_stocktake(first.id, "count-1:close").await?;
    let third = cafe()
        .operations()
        .open_stocktake(NewStocktake::new("count-3", &sale.outlet_key).count(ItemId::new(item), 10))
        .await?;
    assert_eq!(third.status, StocktakeStatus::Open);

    // The database itself rejects a second open row, bypassing the service check.
    let outlet_key = sale.outlet_key.clone();
    let inserted = laravel::db::query!(
        "INSERT INTO matchalatte_stocktakes (key, outlet_key, status, opened_at, created_at, updated_at) \
         VALUES ('count-raw', {outlet_key}, 'open', '2026-01-01 00:00:00', '2026-01-01 00:00:00', '2026-01-01 00:00:00')"
    )
    .update()
    .await;
    assert!(inserted.is_err(), "raw second open row must fail: {inserted:?}");

    Ok(())
}
