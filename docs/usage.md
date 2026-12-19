# Usage

`Cafe` is the entry point. `Cafe::new()` uses the default configuration;
`Cafe::with_config(config)` applies `reservation_mode` and
`order_hold_minutes` to the cashier and rejects any other reservation mode
with `CafeError::InvalidConfig`. Each sub-service is a thin contract surface:
inputs and views belong to this crate, execution stays with the package that
owns the state.

## Onboard an outlet

```rust
use matchalatte_laravel::{Cafe, NewOnboarding, OnboardingStatus};

let run = Cafe::new()
    .operations()
    .onboard_outlet(NewOnboarding::new(
        "onboard-1", "outlet-a", "Outlet A", "Asia/Jakarta", "IDR", "front",
    ))
    .await?;

assert_eq!(run.status, OnboardingStatus::Completed);
```

Onboarding creates the outlet and its first register through the outlet
package, then records the run. It is idempotent by key, and a second run for
the same outlet under a different key is a `CafeError::Conflict`. A failure
writing the run row does not undo the outlet or the register.

## Sell in one call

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

assert_eq!(result.order.status, matchalatte_laravel::OrderStatus::Fulfilled);
```

`SaleInput::new` adds one line (`SaleLine::new(item_id, quantity)`) and
requests fulfillment. `.line(SaleLine::new(..))` adds more lines;
`.without_fulfillment()` leaves the paid order unfulfilled. Each `SaleLine`
accepts an optional variant through its `variant_id` field.

`sell` composes open, line, confirm, pay, and fulfill. It is not one
transaction: if a later step fails, the opened order remains. `sell` passes
the caller's `NewPayment` through unchanged, so attach `.key(..)` for a
retry-safe payment or drive the manual steps below.

## Sell step by step

| Step | Call | Notes |
| --- | --- | --- |
| Open | `orders().open(NewOrder)` | Creates a draft order on an outlet, register, and shift |
| Add line | `orders().add_line(order_id, NewLine)` | Variant and modifier IDs are optional fields |
| Coupon | `orders().apply_coupon(order_id, code)` | Redeems against the draft; a previous active discount is revoked first |
| Confirm | `orders().confirm(order_id, key)` | Idempotent by key |
| Pay | `orders().pay(order_id, NewPayment)` | `NewPayment::new(method, amount, currency)`; `.key(..)` makes retries return the same payment |
| Fulfill | `orders().fulfill(order_id, key)` | Idempotent by key; returns kitchen records |
| Refund | `orders().refund(order_id, NewRefund)` | `NewRefund::new(reason)` refunds every active line; `.key(..)` makes retries safe |
| Void | `orders().void(order_id, reason)` | Before fulfillment only; voiding a void order returns it unchanged |
| Totals | `orders().totals(order_id)` | Current money totals |
| Read | `orders().get(order_id)`, `orders().find(order_id)`, `orders().for_shift(shift_id)` | `find` returns `Ok(None)` for a missing order; `get` returns `NotFound` |

A coupon applied through `Cafe` carries no member redeemer: the cashier falls
back to the order itself as the redeemer, so a per-user usage limit counts
orders, not members, on this surface.

## Receive stock

```rust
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

`NewReceiptLine::new(po_line_id, quantity, unit, accepted, rejected, unit_cost)`
mirrors the receiving line of the purchase order. Create and order the
purchase order through `create_purchase_order` and `order_purchase_order`
above; this section receives against it. The receipt posts accepted
quantities to the stock ledger and returns the receipt key, the purchase order
ID, the outlet key, the line count, and the received item IDs.

## Produce a batch

```rust
let batch = cafe
    .kitchen()
    .produce(NewBatch::new("batch-1", recipe_id, 5, "outlet-a"))
    .await?;
```

`produce` plans, starts, and completes the batch, returning its ledger
movements. Completing an already started batch uses
`kitchen().complete(batch_id, idempotency_key)`.

## Close a shift

```rust
let summary = cafe.outlets().close_shift(shift_id, counted_cash).await?;
```

`open_shift` opens the shift before trading:

```rust
let shift = cafe
    .outlets()
    .open_shift(NewShift::new("outlet-a-shift", outlet_id, register_id, staff_contact_id, 100_000))
    .await?;
```

`close_shift` returns the shift summary with expected cash and the difference
against `counted_cash`. Closing an already closed shift is a
`CafeError::Conflict`.

## Contacts

```rust
let staff = cafe.contacts().create(NewContact::new(ContactKind::Staff, "Ayu")).await?;
let supplier = cafe.contacts().create(NewContact::new(ContactKind::Supplier, "Dairy")).await?;
let found = cafe.contacts().find(staff.id).await?; // Option<ContactView>
```

Contacts cover staff (shift operators), suppliers (purchase orders), and
customers. `NewContact::new(kind, display_name)` accepts `email`, `phone`,
`tax_id`, `address`, and `external_ref` builders.

## Catalogue writes

```rust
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
```

`create_item` enforces the ledger-key rules of the catalogue package.
`add_variant` adds a variant to a product, and `set_price` stores a price with
the same specificity rules as the catalogue resolve. Recipes are created and
activated through the kitchen surface:

```rust
let recipe = cafe
    .kitchen()
    .create_recipe(NewRecipe::new("latte", "latte", latte.id, 1, "pcs").line(milk.id, 150, "ml"))
    .await?;
cafe.kitchen().activate_recipe(recipe.id).await?;
```

## Purchase orders

```rust
let order = cafe
    .procurement()
    .create_purchase_order(
        NewPurchaseOrder::new("po-1", supplier.id, "outlet-a", "IDR")
            .line(NewPurchaseOrderLine::new(milk.id, 1_000, "ml", 5)),
    )
    .await?;
cafe.procurement().order_purchase_order(order.id).await?;
```

The returned view carries its lines, so receiving uses
`order.lines[0].id` as the receipt line's purchase order line.

## Catalogue and loyalty

```rust
let item = cafe.catalog().find_item(item_id).await?; // Option<ItemView>
let expired = cafe.loyalty().expire().await?; // ExpiredPointsView
```

`loyalty().expire()` expires every point entry whose deadline has passed.
Points are earned at full payment when `MATCHALATTE_POINTS_PER_100_MINOR` is
set to a positive rate; the default `0` earns nothing.

## Day operations

```rust
let closed = cafe
    .operations()
    .close_day(
        NewDayClose::new("close-2026-12-15", "outlet-a", "2026-12-15", shift_ids)
            .counted_cash(counted_cash),
    )
    .await?;

let session = cafe
    .operations()
    .open_stocktake(NewStocktake::new("take-1", "outlet-a").count(item_id, 8))
    .await?;

let closed_session = cafe.operations().close_stocktake(session.id, "take-1:close").await?;

let run = cafe
    .operations()
    .reconcile(NewReconciliation::new("recon-1", "outlet-a", period_start, period_end, shift_ids))
    .await?;
```

- `close_day` reads the orders of the given shifts (each shift once), sums
  sales, payments, and refunds, expects cash from captured cash payments minus
  cash refunds, and stores one row per outlet and business date. The same key
  returns the stored close; the same outlet and date under another key is a
  `CafeError::Conflict`. `business_date` must be `YYYY-MM-DD`.
- `open_stocktake` records the expected quantity per item from the ledger and
  the counted quantity per `StocktakeCount`. Counts must be non-empty, unique
  per item, and non-negative, and only one session may be open per outlet. The
  same key returns the stored session.
- `close_stocktake` posts every variance through the ledger once, with
  idempotency keys derived from the session and line IDs. Closing a closed
  session returns it unchanged.
- `reconcile` compares orders, catalogue items, and ledger balances for the
  given shifts and stores the run with its findings (`payment_mismatch`,
  `missing_item`, `missing_ledger_account`). The same key returns the stored
  run without recomputation. The period is stored as a label; reads use
  `shift_ids`.

## Reports

```rust
let summary = cafe.reports().sales_summary(&[order_id_1, order_id_2]).await?;

let snapshot = cafe
    .reports()
    .snapshot(NewReportSnapshot::sales("snap-1", period_start, period_end, shift_ids))
    .await?;
```

`sales_summary` aggregates grand, paid, and change totals over the given
orders; missing orders are skipped. `snapshot` writes one immutable row per
key over the orders of the given shifts; the same key returns the first
snapshot.

## Next

- [Errors](errors.md) for the error variants and recovery.
- [Architecture](architecture.md) for the contract tree and placement rules.
