//! The full business-day chain through the `Cafe` facade.
//!
//! Every operation runs through the `matchalatte` API, as a consumer
//! application would. The ledger is read only to assert the state the chain
//! produced.

pub mod common;

use laravel::Application;

use jambubiji_laravel::Ledger;
use matchalatte_laravel::{
    Cafe, Channel, ContactKind, ItemId, NewBatch, NewContact, NewItem, NewOrder, NewPayment, NewPrice, NewProduct,
    NewPurchaseOrder, NewPurchaseOrderLine, NewReceipt, NewReceiptLine, NewRecipe, NewRefund, NewShift, OrderStatus,
    PaymentMethod, SaleInput, SaleLine, ShiftStatus, StockMode,
};

fn cafe() -> Cafe {
    Cafe::new()
}

#[laravel::test(app = common::create)]
async fn receives_produces_sells_refunds_and_closes_the_shift(_app: Application) -> laravel::Result<()> {
    let cafe = cafe();

    // Staff and supplier contacts, then the outlet and its first register.
    let staff = cafe
        .contacts()
        .create(NewContact::new(ContactKind::Staff, "Ayu"))
        .await?;
    let supplier = cafe
        .contacts()
        .create(NewContact::new(ContactKind::Supplier, "Dairy"))
        .await?;

    let run = cafe
        .operations()
        .onboard_outlet(matchalatte_laravel::NewOnboarding::new(
            "onboard-1",
            "outlet-a",
            "Outlet A",
            "Asia/Jakarta",
            "IDR",
            "front",
        ))
        .await?;

    let shift = cafe
        .outlets()
        .open_shift(NewShift::new(
            "outlet-a-shift",
            run.outlet_id,
            run.register_id,
            staff.id,
            100_000,
        ))
        .await?;
    assert_eq!(shift.status, ShiftStatus::Open);

    let location = format!("outlet:{}", "outlet-a");

    // Receive 1000 ml of milk against a purchase order.
    let milk = cafe
        .catalog()
        .create_item(NewItem::ingredient("milk", "Milk", "ml", "stock:milk"))
        .await?;

    let order = cafe
        .procurement()
        .create_purchase_order(
            NewPurchaseOrder::new("po-1", supplier.id, "outlet-a", "IDR")
                .line(NewPurchaseOrderLine::new(milk.id, 1_000, "ml", 5)),
        )
        .await?;
    let po_line_id = order.lines[0].id;

    cafe.procurement().order_purchase_order(order.id).await?;

    cafe.procurement()
        .receive(NewReceipt::new(
            "receipt-1",
            order.id.get(),
            "outlet-a",
            vec![NewReceiptLine::new(po_line_id.get(), 1_000, "ml", 1_000, 0, 5)],
        ))
        .await?;

    let milk_balance = Ledger::new()
        .balance("stock:milk", &location)
        .await?
        .expect("milk balance");
    assert_eq!(milk_balance.quantity, 1_000);

    // A stocked latte product at 15.00 and a recipe that uses 150 ml of milk.
    let latte = cafe
        .catalog()
        .create_item(NewItem::product("latte", "Latte", "pcs").ledger_key("stock:latte"))
        .await?;
    let product = cafe
        .catalog()
        .create_product(NewProduct::new(latte.id, "Drink", StockMode::Stocked))
        .await?;
    cafe.catalog()
        .set_price(NewPrice::new(product.id, Channel::DineIn, 15_000, "IDR"))
        .await?;

    let recipe = cafe
        .kitchen()
        .create_recipe(NewRecipe::new("latte", "latte", latte.id, 1, "pcs").line(milk.id, 150, "ml"))
        .await?;
    cafe.kitchen().activate_recipe(recipe.id).await?;

    // Produce five lattes: 750 ml of milk becomes five stocked units.
    let batch = cafe
        .kitchen()
        .produce(NewBatch::new("batch-1", recipe.id, 5, "outlet-a"))
        .await?;
    assert_eq!(batch.status, matchalatte_laravel::BatchStatus::Completed);

    let milk_balance = Ledger::new()
        .balance("stock:milk", &location)
        .await?
        .expect("milk balance");
    assert_eq!(milk_balance.quantity, 250);
    let latte_balance = Ledger::new()
        .balance("stock:latte", &location)
        .await?
        .expect("latte balance");
    assert_eq!(latte_balance.quantity, 5);

    // Sell two lattes in one call.
    let sold = cafe
        .sell(SaleInput::new(
            NewOrder::new(run.outlet_id, run.register_id, shift.id, Channel::DineIn, "IDR"),
            SaleLine::new(ItemId::new(latte.id.get()), 2),
            NewPayment::new(PaymentMethod::Cash, 30_000, "IDR").key("chain:sale:pay"),
        ))
        .await?;
    assert_eq!(sold.order.status, OrderStatus::Fulfilled);

    let latte_balance = Ledger::new()
        .balance("stock:latte", &location)
        .await?
        .expect("latte balance");
    assert_eq!(latte_balance.quantity, 3);

    // Refund the whole sale; the stocked units return to the shelf.
    let refund = cafe
        .orders()
        .refund(
            sold.order.id,
            NewRefund::new("customer changed mind").key("chain:refund"),
        )
        .await?;
    assert_eq!(refund.amount, 30_000);

    let refunded = cafe.orders().get(sold.order.id).await?;
    assert_eq!(refunded.status, OrderStatus::Refunded);

    let latte_balance = Ledger::new()
        .balance("stock:latte", &location)
        .await?
        .expect("latte balance");
    assert_eq!(latte_balance.quantity, 5);

    // The cash payment and its cash refund cancel out over the opening float.
    let summary = cafe.outlets().close_shift(shift.id, 100_000).await?;
    assert_eq!(summary.status, ShiftStatus::Closed);
    assert_eq!(summary.expected_cash, 100_000);
    assert_eq!(summary.difference, 0);

    Ok(())
}
