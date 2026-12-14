# Recipes

Concrete tasks for `matchalatte-laravel` 0.1.0.

## 1. Install and register

```toml
[dependencies]
matchalatte-laravel = { path = "../matchalatte-laravel-rust", features = ["sqlite"] }
laravel-rust = { version = "0.3.0", features = ["database-sqlite"] }
```

```rust
use laravel::Application;
use matchalatte_laravel::register;

let _app = Application::configure()
    .with_providers(|providers| {
        register(providers);
    })
    .create();
```

Run `laravel migrate`. The crate is not published at 0.1.0, hence the path dependency.

## 2. Onboard the first outlet

```rust
use matchalatte_laravel::{Cafe, NewOnboarding};

let run = Cafe::new()
    .operations()
    .onboard_outlet(NewOnboarding::new(
        "onboard-1", "outlet-a", "Outlet A", "Asia/Jakarta", "IDR", "front",
    ))
    .await?;
```

The same key returns the stored run. A second key for the same outlet is `CafeError::Conflict`.

## 3. Sell in one call

```rust
use matchalatte_laravel::{
    Cafe, Channel, ItemId, NewOrder, NewPayment, OutletId, PaymentMethod, RegisterId, SaleInput,
    SaleLine, ShiftId,
};

let result = Cafe::new()
    .sell(SaleInput::new(
        NewOrder::new(OutletId::new(1), RegisterId::new(1), ShiftId::new(7), Channel::DineIn, "IDR"),
        SaleLine::new(ItemId::new(42), 2),
        NewPayment::new(PaymentMethod::Cash, 20_000, "IDR").key("sale-1:pay"),
    ))
    .await?;
```

Add lines with `.line(SaleLine::new(item_id, quantity))`; skip fulfillment with
`.without_fulfillment()`. `sell` is not one transaction: a later failure leaves the
opened order in place.

## 4. Manual order steps

```rust
use matchalatte_laravel::{Cafe, ItemId, NewLine, NewPayment, PaymentMethod};

let orders = Cafe::new().orders();
let order = orders.open(input).await?;
orders.add_line(order.id, NewLine::new(item_id, 1)).await?;
orders.apply_coupon(order.id, "SAVE10").await?;
orders.confirm(order.id, "order-1:confirm").await?;
let payment = orders
    .pay(order.id, NewPayment::new(PaymentMethod::Cash, 10_000, "IDR").key("order-1:pay"))
    .await?;
orders.fulfill(order.id, "order-1:fulfill").await?;
```

Retry `pay` with the same key to get the same payment back. `void` works only before
fulfillment; voiding a void order returns it unchanged.

## 5. Refund

```rust
use matchalatte_laravel::NewRefund;

let refund = cafe
    .orders()
    .refund(order_id, NewRefund::new("customer changed mind").key("order-1:refund"))
    .await?;
```

`NewRefund::new(reason)` refunds every active line. `.lines(..)` narrows the lines,
`.amount(..)` sets the amount, and `.method(..)` changes the return method.

## 6. Receive stock against a purchase order

```rust
use matchalatte_laravel::{NewReceipt, NewReceiptLine};

let receipt = cafe
    .procurement()
    .receive(NewReceipt::new(
        "receipt-1",
        purchase_order_id,
        "outlet-a",
        vec![NewReceiptLine::new(po_line_id, 1_000, "g", 1_000, 0, 120)],
    ))
    .await?;
```

Accepted quantities post to the stock ledger. Create and order the purchase order through the `Cafe` surface first (recipe 11).

## 7. Produce a batch

```rust
use matchalatte_laravel::NewBatch;

let batch = cafe
    .kitchen()
    .produce(NewBatch::new("batch-1", recipe_id, 5, "outlet-a"))
    .await?;
```

`produce` plans, starts, and completes. Use `kitchen().complete(batch_id, key)` to
finish a batch that is already in progress.

## 8. Close a shift

```rust
let summary = cafe.outlets().close_shift(shift_id, counted_cash).await?;
```

There is no open-shift call on `Cafe` at 0.1.0; shifts are opened through the outlet
package. Closing a closed shift returns `CafeError::Conflict`.

## 9. Close the day, stocktake, reconcile

```rust
use matchalatte_laravel::{NewDayClose, NewReconciliation, NewStocktake};

let closed = cafe
    .operations()
    .close_day(NewDayClose::new("close-1", "outlet-a", "2026-12-15", shift_ids).counted_cash(counted))
    .await?;

let session = cafe
    .operations()
    .open_stocktake(NewStocktake::new("take-1", "outlet-a").count(item_id, 8))
    .await?;
let done = cafe.operations().close_stocktake(session.id, "take-1:close").await?;

let run = cafe
    .operations()
    .reconcile(NewReconciliation::new("recon-1", "outlet-a", period_start, period_end, shift_ids))
    .await?;
```

Repeated shift IDs are read once. Reconciliation findings are written with the run
and never recomputed; the period is stored but reads use `shift_ids`.

## 10. Reports and loyalty expiry

```rust
let summary = cafe.reports().sales_summary(&order_ids).await?;
let snapshot = cafe
    .reports()
    .snapshot(NewReportSnapshot::sales("snap-1", period_start, period_end, shift_ids))
    .await?;
let expired = cafe.loyalty().expire().await?;
```

`sales_summary` skips missing orders. `snapshot` with a repeated key returns the
first snapshot.

## 11. Contacts, shift opening, catalogue, purchase orders, recipes

```rust
use matchalatte_laravel::{
    Cafe, Channel, ContactKind, NewContact, NewItem, NewPrice, NewProduct, NewPurchaseOrder,
    NewPurchaseOrderLine, NewRecipe, NewShift, StockMode,
};

let cafe = Cafe::new();
let staff = cafe.contacts().create(NewContact::new(ContactKind::Staff, "Ayu")).await?;
let supplier = cafe.contacts().create(NewContact::new(ContactKind::Supplier, "Dairy")).await?;

let shift = cafe
    .outlets()
    .open_shift(NewShift::new("outlet-a-shift", outlet_id, register_id, staff.id, 100_000))
    .await?;

let milk = cafe
    .catalog()
    .create_item(NewItem::ingredient("milk", "Milk", "ml", "stock:milk"))
    .await?;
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

let order = cafe
    .procurement()
    .create_purchase_order(
        NewPurchaseOrder::new("po-1", supplier.id, "outlet-a", "IDR")
            .line(NewPurchaseOrderLine::new(milk.id, 1_000, "ml", 5)),
    )
    .await?;
cafe.procurement().order_purchase_order(order.id).await?;

let recipe = cafe
    .kitchen()
    .create_recipe(NewRecipe::new("latte", "latte", latte.id, 1, "pcs").line(milk.id, 150, "ml"))
    .await?;
cafe.kitchen().activate_recipe(recipe.id).await?;
```

This is the consumer-pure setup the end-to-end chain test drives: contacts,
onboarding, shift opening, catalogue writes, purchase order, recipe, production,
sale, refund, and shift close all go through `matchalatte_laravel`.
