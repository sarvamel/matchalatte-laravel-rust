//! End-to-end tests for the `Cafe` facade.

pub mod common;

use laravel::Application;

use jambubiji_laravel::Ledger;
use matchalatte_laravel::{
    Cafe, CafeError, Channel, ItemId, MemberId, NewLine, NewOrder, NewPayment, NewReceipt, NewReceiptLine, NewRefund,
    OrderStatus, OutletId, PaymentMethod, RegisterId, ShiftId, ShiftStatus,
};
use salakbali_laravel::{ContactKind, Contacts, NewContact};
use sirsakratu_laravel::{NewPurchaseOrder, NewPurchaseOrderLine, Procurement};

fn cafe() -> Cafe {
    Cafe::new()
}

#[laravel::test(app = common::create)]
async fn opens_confirms_and_pays_an_order(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;

    let order = cafe()
        .orders()
        .open(NewOrder::new(
            OutletId::new(sale.outlet_id),
            RegisterId::new(sale.register_id),
            ShiftId::new(sale.shift_id),
            Channel::DineIn,
            "IDR",
        ))
        .await?;
    assert_eq!(order.status, OrderStatus::Draft);

    cafe()
        .orders()
        .add_line(order.id, NewLine::new(ItemId::new(item), 2))
        .await?;

    cafe().orders().confirm(order.id, "order-1:confirm").await?;

    let payment = NewPayment::new(PaymentMethod::Cash, 20_000, "IDR").key("order-1:pay");
    let first = cafe().orders().pay(order.id, payment.clone()).await?;
    let second = cafe().orders().pay(order.id, payment).await?;
    assert_eq!(first.id, second.id);

    let paid = cafe().orders().get(order.id).await?;
    assert_eq!(paid.status, OrderStatus::Paid);
    assert_eq!(paid.grand_total, 20_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn fulfills_a_stocked_order_and_moves_stock(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 10).await;

    let order = cafe()
        .orders()
        .open(NewOrder::new(
            OutletId::new(sale.outlet_id),
            RegisterId::new(sale.register_id),
            ShiftId::new(sale.shift_id),
            Channel::DineIn,
            "IDR",
        ))
        .await?;
    cafe()
        .orders()
        .add_line(order.id, NewLine::new(ItemId::new(item), 3))
        .await?;
    cafe().orders().confirm(order.id, "order-1:confirm").await?;
    cafe()
        .orders()
        .pay(order.id, NewPayment::new(PaymentMethod::Cash, 30_000, "IDR"))
        .await?;

    let result = cafe().orders().fulfill(order.id, "matchalatte:order:1:fulfill").await?;
    assert_eq!(result.order.status, OrderStatus::Fulfilled);

    let location = format!("outlet:{}", sale.outlet_key);
    let balance = Ledger::new().balance(&ledger_key, &location).await?.expect("balance");
    assert_eq!(balance.quantity, 7);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn sells_in_one_call(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 5).await;

    let result = cafe()
        .sell(matchalatte_laravel::SaleInput::new(
            NewOrder::new(
                OutletId::new(sale.outlet_id),
                RegisterId::new(sale.register_id),
                ShiftId::new(sale.shift_id),
                Channel::DineIn,
                "IDR",
            ),
            matchalatte_laravel::SaleLine::new(ItemId::new(item), 2),
            NewPayment::new(PaymentMethod::Cash, 20_000, "IDR"),
        ))
        .await?;

    assert_eq!(result.order.status, OrderStatus::Fulfilled);
    assert_eq!(result.payments.len(), 1);
    assert!(result.fulfillment.is_some());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn produces_a_batch_from_a_recipe(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (_, ingredient_key, recipe_id) = common::prepared("latte", 15_000).await;
    common::stock(&ingredient_key, &sale.outlet_key, 1_000).await;

    let result = cafe()
        .kitchen()
        .produce(matchalatte_laravel::NewBatch::new(
            "batch-1",
            recipe_id.into(),
            5,
            "outlet-a",
        ))
        .await?;

    assert_eq!(result.status, matchalatte_laravel::BatchStatus::Completed);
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
            NewPurchaseOrder::new("po-1", supplier.id, &sale.outlet_key, "IDR")
                .line(NewPurchaseOrderLine::new(item.id, 1_000, "g", 120)),
        )
        .await?;
    let line = Procurement::new().po_lines(purchase_order.id).await?.remove(0);

    Procurement::new().order(purchase_order.id).await?;

    let receipt = cafe()
        .procurement()
        .receive(NewReceipt::new(
            "receipt-1",
            purchase_order.id,
            &sale.outlet_key,
            vec![NewReceiptLine::new(line.id, 1_000, "g", 1_000, 0, 120)],
        ))
        .await?;

    assert_eq!(receipt.key, "receipt-1");
    assert_eq!(receipt.received_items.len(), 1);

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
        .orders()
        .open(NewOrder::new(
            OutletId::new(sale.outlet_id),
            RegisterId::new(sale.register_id),
            ShiftId::new(sale.shift_id),
            Channel::DineIn,
            "IDR",
        ))
        .await?;
    cafe()
        .orders()
        .add_line(order.id, NewLine::new(ItemId::new(item), 1))
        .await?;
    cafe().orders().confirm(order.id, "order-1:confirm").await?;
    cafe()
        .orders()
        .pay(order.id, NewPayment::new(PaymentMethod::Cash, 10_000, "IDR"))
        .await?;

    let summary = cafe()
        .outlets()
        .close_shift(ShiftId::new(sale.shift_id), 110_000)
        .await?;

    assert_eq!(summary.status, ShiftStatus::Closed);
    assert_eq!(summary.expected_cash, 110_000);
    assert_eq!(summary.difference, 0);

    // A closed shift cannot close twice.
    let error = cafe()
        .outlets()
        .close_shift(ShiftId::new(sale.shift_id), 110_000)
        .await
        .unwrap_err();
    assert!(matches!(error, CafeError::Conflict { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn refunds_a_paid_order(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    let order = cafe()
        .orders()
        .open(NewOrder::new(
            OutletId::new(sale.outlet_id),
            RegisterId::new(sale.register_id),
            ShiftId::new(sale.shift_id),
            Channel::DineIn,
            "IDR",
        ))
        .await?;
    cafe()
        .orders()
        .add_line(order.id, NewLine::new(ItemId::new(item), 1))
        .await?;
    cafe().orders().confirm(order.id, "order-1:confirm").await?;
    cafe()
        .orders()
        .pay(
            order.id,
            NewPayment::new(PaymentMethod::Cash, 10_000, "IDR").key("order-1:pay"),
        )
        .await?;

    let refund = cafe()
        .orders()
        .refund(order.id, NewRefund::new("customer changed mind").key("order-1:refund"))
        .await?;

    assert_eq!(refund.order_id, order.id);
    assert_eq!(refund.amount, 10_000);

    let refunded = cafe().orders().get(order.id).await?;
    assert_eq!(refunded.status, OrderStatus::Refunded);

    Ok(())
}

#[test]
fn rejects_an_unknown_reservation_mode() {
    let config = matchalatte_laravel::MatchalatteConfig {
        reservation_mode: "hold".to_owned(),
        ..matchalatte_laravel::MatchalatteConfig::default()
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
fn claim_mode_builds_a_cafe() {
    let config = matchalatte_laravel::MatchalatteConfig {
        reservation_mode: "claim".to_owned(),
        order_hold_minutes: 10,
        ..matchalatte_laravel::MatchalatteConfig::default()
    };
    let cafe = Cafe::with_config(config).expect("cafe");

    assert_eq!(cafe.config().currency, "IDR");
}

#[test]
fn rejects_a_negative_points_rate() {
    let config = matchalatte_laravel::MatchalatteConfig {
        points_per_100_minor: -1,
        ..matchalatte_laravel::MatchalatteConfig::default()
    };

    assert!(matches!(
        Cafe::with_config(config),
        Err(CafeError::InvalidConfig {
            name: "points_per_100_minor",
            ..
        })
    ));
}

#[laravel::test(app = common::create)]
async fn earns_no_points_at_the_default_rate(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 5).await;

    let customer = cafe()
        .contacts()
        .create(matchalatte_laravel::NewContact::new(
            matchalatte_laravel::ContactKind::Customer,
            "Bella",
        ))
        .await?;
    let member = markisaungu_laravel::Loyalty::new()
        .enroll(customer.id.get(), "BELLA-1")
        .await
        .expect("enroll member");

    let result = cafe()
        .sell(matchalatte_laravel::SaleInput::new(
            NewOrder::new(
                OutletId::new(sale.outlet_id),
                RegisterId::new(sale.register_id),
                ShiftId::new(sale.shift_id),
                Channel::DineIn,
                "IDR",
            )
            .member(MemberId::new(member.id)),
            matchalatte_laravel::SaleLine::new(ItemId::new(item), 1),
            NewPayment::new(PaymentMethod::Cash, 10_000, "IDR"),
        ))
        .await?;

    assert_eq!(result.order.status, OrderStatus::Fulfilled);
    assert_eq!(
        markisaungu_laravel::Loyalty::new()
            .balance(member.id)
            .await
            .expect("member balance"),
        0
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn earns_points_on_sale_and_reverses_them_on_refund(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 5).await;

    let cafe = Cafe::with_config(matchalatte_laravel::MatchalatteConfig {
        points_per_100_minor: 10,
        ..matchalatte_laravel::MatchalatteConfig::default()
    })?;

    let customer = cafe
        .contacts()
        .create(matchalatte_laravel::NewContact::new(
            matchalatte_laravel::ContactKind::Customer,
            "Bella",
        ))
        .await?;
    let member = markisaungu_laravel::Loyalty::new()
        .enroll(customer.id.get(), "BELLA-1")
        .await
        .expect("enroll member");

    let result = cafe
        .sell(matchalatte_laravel::SaleInput::new(
            NewOrder::new(
                OutletId::new(sale.outlet_id),
                RegisterId::new(sale.register_id),
                ShiftId::new(sale.shift_id),
                Channel::DineIn,
                "IDR",
            )
            .member(MemberId::new(member.id)),
            matchalatte_laravel::SaleLine::new(ItemId::new(item), 1),
            NewPayment::new(PaymentMethod::Cash, 10_000, "IDR"),
        ))
        .await?;

    assert_eq!(result.order.status, OrderStatus::Fulfilled);
    assert_eq!(
        markisaungu_laravel::Loyalty::new()
            .balance(member.id)
            .await
            .expect("member balance"),
        1000
    );

    let refund = cafe
        .orders()
        .refund(
            result.order.id,
            NewRefund::new("customer changed mind").key("order-1:refund"),
        )
        .await?;
    assert_eq!(refund.amount, 10_000);
    assert_eq!(
        markisaungu_laravel::Loyalty::new()
            .balance(member.id)
            .await
            .expect("member balance"),
        0
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn voids_an_order_and_returns_the_payment(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;
    let order = cafe()
        .orders()
        .open(NewOrder::new(
            OutletId::new(sale.outlet_id),
            RegisterId::new(sale.register_id),
            ShiftId::new(sale.shift_id),
            Channel::DineIn,
            "IDR",
        ))
        .await?;
    cafe()
        .orders()
        .add_line(order.id, NewLine::new(ItemId::new(item), 1))
        .await?;
    cafe().orders().confirm(order.id, "order-1:confirm").await?;
    cafe()
        .orders()
        .pay(order.id, NewPayment::new(PaymentMethod::Cash, 10_000, "IDR"))
        .await?;

    let voided = cafe()
        .orders()
        .void(order.id, "customer cancelled before pickup")
        .await?;

    assert_eq!(voided.status, OrderStatus::Void);
    assert_eq!(voided.paid_total, 0);

    let again = cafe()
        .orders()
        .void(order.id, "customer cancelled before pickup")
        .await?;
    assert_eq!(again.status, OrderStatus::Void);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn refuses_to_void_a_fulfilled_order(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 5).await;

    let order = cafe()
        .orders()
        .open(NewOrder::new(
            OutletId::new(sale.outlet_id),
            RegisterId::new(sale.register_id),
            ShiftId::new(sale.shift_id),
            Channel::DineIn,
            "IDR",
        ))
        .await?;
    cafe()
        .orders()
        .add_line(order.id, NewLine::new(ItemId::new(item), 1))
        .await?;
    cafe().orders().confirm(order.id, "order-1:confirm").await?;
    cafe()
        .orders()
        .pay(order.id, NewPayment::new(PaymentMethod::Cash, 10_000, "IDR"))
        .await?;
    cafe().orders().fulfill(order.id, "order-1:fulfill").await?;

    let error = cafe().orders().void(order.id, "too late").await.unwrap_err();

    assert!(matches!(error, CafeError::Rejected { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn coupon_limits_count_per_member_across_orders(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, ledger_key) = common::stocked("latte", 10_000).await;
    common::stock(&ledger_key, &sale.outlet_key, 5).await;

    let mut coupon = nanasmuda_laravel::NewCoupon::percent("SAVE10", 1000);
    coupon.usage_limit_per_user = Some(1);
    nanasmuda_laravel::CouponEngine::new("IDR")
        .create(coupon)
        .await
        .expect("create coupon");

    let customer = cafe()
        .contacts()
        .create(matchalatte_laravel::NewContact::new(
            matchalatte_laravel::ContactKind::Customer,
            "Bella",
        ))
        .await?;
    let member = markisaungu_laravel::Loyalty::new()
        .enroll(customer.id.get(), "BELLA-1")
        .await
        .expect("enroll member");

    let draft = |member_id: i64| {
        NewOrder::new(
            OutletId::new(sale.outlet_id),
            RegisterId::new(sale.register_id),
            ShiftId::new(sale.shift_id),
            Channel::DineIn,
            "IDR",
        )
        .member(MemberId::new(member_id))
    };

    let first = cafe().orders().open(draft(member.id)).await?;
    cafe()
        .orders()
        .add_line(first.id, NewLine::new(ItemId::new(item), 1))
        .await?;
    let applied = cafe().orders().apply_coupon(first.id, "SAVE10").await?;
    assert_eq!(applied.discount, 1000);

    let second = cafe().orders().open(draft(member.id)).await?;
    cafe()
        .orders()
        .add_line(second.id, NewLine::new(ItemId::new(item), 1))
        .await?;
    let error = cafe().orders().apply_coupon(second.id, "SAVE10").await.unwrap_err();
    assert!(
        matches!(error, CafeError::Conflict { .. }),
        "second redemption by the same member: {error:?}"
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn unknown_coupon_code_is_invalid_input(_app: Application) -> laravel::Result<()> {
    let sale = common::sale("outlet-a").await;
    let (item, _) = common::stocked("latte", 10_000).await;

    let order = cafe()
        .orders()
        .open(NewOrder::new(
            OutletId::new(sale.outlet_id),
            RegisterId::new(sale.register_id),
            ShiftId::new(sale.shift_id),
            Channel::DineIn,
            "IDR",
        ))
        .await?;
    cafe()
        .orders()
        .add_line(order.id, NewLine::new(ItemId::new(item), 1))
        .await?;

    let error = cafe().orders().apply_coupon(order.id, "NOPE").await.unwrap_err();
    assert!(
        matches!(error, CafeError::InvalidInput { field: "coupon", .. }),
        "unknown code: {error:?}"
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn apply_coupon_to_a_missing_order_is_not_found(_app: Application) -> laravel::Result<()> {
    let error = cafe()
        .orders()
        .apply_coupon(matchalatte_laravel::OrderId::new(999_999), "SAVE10")
        .await
        .unwrap_err();

    assert!(
        matches!(error, CafeError::NotFound { entity: "order", .. }),
        "missing order: {error:?}"
    );

    Ok(())
}
