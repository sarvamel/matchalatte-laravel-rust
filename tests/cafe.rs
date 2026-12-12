//! End-to-end tests for the `Cafe` facade.

pub mod common;

use laravel::Application;

use jambubiji_laravel::Ledger;
use jeruknipis_laravel::{JerukError, ShiftStatus};
use matchalatte_laravel::{Cafe, CafeError, MatchaLatteConfig};
use nanasmadu_laravel::Channel;
use salakbali_laravel::{ContactKind, Contacts, NewContact};
use sirsakratu_laravel::{NewReceipt, NewReceiptLine, Procurement};

use lecibangkok_laravel::{AddLine, NewOrder, OrderStatus, Payment, PaymentMethodInput};

fn cafe() -> Cafe {
    Cafe::new()
}

#[laravel::test(app = common::create)]
async fn opens_confirms_and_pays_an_order(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;

    let order = cafe()
        .open_order(NewOrder::new(
            sale.outlet_id,
            sale.register_id,
            sale.shift_id,
            Channel::DineIn,
            "IDR",
        ))
        .await?;
    assert_eq!(order.status, OrderStatus::Draft);

    cafe().cashier().add_line(order.id, AddLine::new(item, 2)).await?;

    let paid = cafe()
        .checkout(order.id, Payment::new(PaymentMethodInput::Cash, 20_000, "IDR"))
        .await?;
    assert_eq!(paid.status, OrderStatus::Paid);
    assert_eq!(paid.grand_total, 20_000);

    // A retried checkout returns the same paid order and takes no cash twice.
    let again = cafe()
        .checkout(order.id, Payment::new(PaymentMethodInput::Cash, 20_000, "IDR"))
        .await?;
    assert_eq!(again.status, OrderStatus::Paid);

    let payments = cafe().cashier().payments(order.id).await?;
    assert_eq!(payments.len(), 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn fulfills_a_stocked_order_and_moves_stock(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 10).await;

    let order = cafe()
        .open_order(NewOrder::new(
            sale.outlet_id,
            sale.register_id,
            sale.shift_id,
            Channel::DineIn,
            "IDR",
        ))
        .await?;
    cafe().cashier().add_line(order.id, AddLine::new(item, 3)).await?;
    cafe()
        .checkout(order.id, Payment::new(PaymentMethodInput::Cash, 30_000, "IDR"))
        .await?;

    let result = cafe().fulfill(order.id, "matchalatte:order:1:fulfill").await?;
    assert_eq!(result.order.status, OrderStatus::Fulfilled);

    let location = format!("outlet:{}", sale.outlet_key);
    let balance = Ledger::new().balance(&ledger_key, &location).await?.expect("balance");
    assert_eq!(balance.quantity, 7);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn produces_a_batch_from_a_recipe(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (_, ingredient_key, recipe_id) = common::prepared("latte", 15_000).await;
    common::stock(&ingredient_key, &sale.outlet_key, 1_000).await;

    let result = cafe()
        .produce(manggagedong_laravel::NewBatch::new("batch-1", recipe_id, 5, "outlet-a"))
        .await?;

    assert_eq!(result.batch.status, manggagedong_laravel::BatchStatus::Completed);
    assert_eq!(result.movements.len(), 2);

    let location = format!("outlet:{}", sale.outlet_key);
    let balance = Ledger::new()
        .balance(&ingredient_key, &location)
        .await?
        .expect("balance");
    // Five drinks take 750 ml of milk.
    assert_eq!(balance.quantity, 250);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn receives_stock_against_a_purchase_order(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let supplier = Contacts::new()
        .create(NewContact::new(ContactKind::Supplier, "Roaster"))
        .await?;
    let item = nanasmadu_laravel::Catalog::new()
        .create_item(nanasmadu_laravel::NewItem::ingredient(
            "beans",
            "Beans",
            "g",
            "stock:beans",
        ))
        .await?;
    let purchase_order = Procurement::new()
        .create_po(
            sirsakratu_laravel::NewPurchaseOrder::new("po-1", supplier.id, &sale.outlet_key, "IDR")
                .line(sirsakratu_laravel::NewPurchaseOrderLine::new(item.id, 1_000, "g", 120)),
        )
        .await?;
    let line = Procurement::new().po_lines(purchase_order.id).await?.remove(0);

    Procurement::new().order(purchase_order.id).await?;

    let receipt = cafe()
        .receive_stock(NewReceipt::new(
            "receipt-1",
            purchase_order.id,
            &sale.outlet_key,
            vec![NewReceiptLine::new(line.id, 1_000, "g", 1_000, 0, 120)],
        ))
        .await?;

    assert_eq!(receipt.receipt.key, "receipt-1");

    let location = format!("outlet:{}", sale.outlet_key);
    let balance = Ledger::new().balance("stock:beans", &location).await?.expect("balance");
    assert_eq!(balance.quantity, 1_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn closes_a_shift_with_the_drawer_cash(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    let order = cafe()
        .open_order(NewOrder::new(
            sale.outlet_id,
            sale.register_id,
            sale.shift_id,
            Channel::DineIn,
            "IDR",
        ))
        .await?;
    cafe().cashier().add_line(order.id, AddLine::new(item, 1)).await?;
    cafe()
        .checkout(order.id, Payment::new(PaymentMethodInput::Cash, 10_000, "IDR"))
        .await?;

    let summary = cafe().close_shift(sale.shift_id, 110_000).await?;

    assert_eq!(summary.shift.status, ShiftStatus::Closed);
    assert_eq!(summary.expected_cash, 110_000);
    assert_eq!(summary.difference, 0);

    // A closed shift cannot close twice.
    let error = cafe().close_shift(sale.shift_id, 110_000).await.unwrap_err();
    assert!(matches!(error, CafeError::Outlets(JerukError::ShiftClosed(_))));

    Ok(())
}

#[test]
fn rejects_an_unknown_reservation_mode() {
    let config = MatchaLatteConfig {
        reservation_mode: "hold".to_owned(),
        ..MatchaLatteConfig::default()
    };

    assert!(matches!(
        Cafe::with_config(config),
        Err(CafeError::InvalidConfig {
            name: "reservation_mode",
            ..
        })
    ));
}

#[test]
fn claim_mode_configures_the_cashier() {
    let config = MatchaLatteConfig {
        reservation_mode: "claim".to_owned(),
        order_hold_minutes: 10,
        ..MatchaLatteConfig::default()
    };
    let cafe = Cafe::with_config(config).expect("cafe");

    assert_eq!(
        cafe.cashier().config().reservation_mode,
        lecibangkok_laravel::ReservationMode::Claim
    );
    assert_eq!(cafe.cashier().config().hold_seconds, 600);
    assert_eq!(cafe.config().currency, "IDR");
}
