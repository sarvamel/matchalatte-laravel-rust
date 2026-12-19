# Architecture

The public contract lives under `src/structs/`. Every type there belongs to
`matchalatte`; a lower package type never appears in a public signature.

Positioning and invariants are specified in [Specification](specification.md);
remaining work and the decision backlog are in
[Development direction](development-direction.md).

## Contract tree

```text
src/structs/
├── mod.rs                     declarations and re-exports
├── ids.rs                     typed-identifier macro table
├── error.rs                   CafeResult alias
├── item_view.rs               ItemView
├── expired_points_view.rs     ExpiredPointsView
├── sales_summary_view.rs      SalesSummaryView
├── shift_summary_view.rs      ShiftSummaryView
├── enums/
│   ├── mod.rs
│   ├── batch_status.rs
│   ├── cafe_error.rs
│   ├── channel.rs
│   ├── contact_kind.rs
│   ├── item_kind.rs
│   ├── onboarding_status.rs
│   ├── order_status.rs
│   ├── payment_method.rs
│   ├── purchase_order_status.rs
│   ├── reconciliation_status.rs
│   ├── report_kind.rs
│   ├── shift_status.rs
│   ├── stock_mode.rs
│   └── stocktake_status.rs
├── catalog/
│   ├── mod.rs
│   ├── new_item.rs
│   ├── new_price.rs
│   ├── new_product.rs
│   ├── new_variant.rs
│   ├── price_view.rs
│   ├── product_view.rs
│   └── variant_view.rs
├── contacts/
│   ├── mod.rs
│   ├── new_contact.rs
│   └── contact_view.rs
├── day_close/
│   ├── mod.rs
│   ├── new_day_close.rs
│   └── day_close_view.rs
├── kitchen/
│   ├── mod.rs
│   ├── new_batch.rs
│   ├── new_recipe.rs
│   ├── new_recipe_line.rs
│   ├── batch_movement_view.rs
│   ├── batch_view.rs
│   └── recipe_view.rs
├── onboarding/
│   ├── mod.rs
│   ├── new_onboarding.rs
│   └── onboarding_view.rs
├── order/
│   ├── mod.rs
│   ├── new_order.rs
│   ├── new_line.rs
│   ├── new_payment.rs
│   ├── new_refund.rs
│   ├── sale_line.rs
│   ├── sale_input.rs
│   ├── sale_result.rs
│   ├── order_view.rs
│   ├── line_view.rs
│   ├── payment_view.rs
│   ├── refund_view.rs
│   ├── discount_view.rs
│   ├── totals_view.rs
│   ├── fulfillment_line_view.rs
│   └── fulfillment_view.rs
├── outlets/
│   ├── mod.rs
│   ├── new_shift.rs
│   └── shift_view.rs
├── procurement/
│   ├── mod.rs
│   ├── new_purchase_order.rs
│   ├── new_purchase_order_line.rs
│   ├── new_receipt.rs
│   ├── new_receipt_line.rs
│   ├── purchase_order_line_view.rs
│   ├── purchase_order_view.rs
│   └── receipt_view.rs
├── reconciliation/
│   ├── mod.rs
│   ├── new_reconciliation.rs
│   ├── reconciliation_finding_view.rs
│   └── reconciliation_view.rs
├── report_snapshot/
│   ├── mod.rs
│   ├── new_report_snapshot.rs
│   └── report_snapshot_view.rs
└── stocktake/
    ├── mod.rs
    ├── new_stocktake.rs
    ├── stocktake_count.rs
    ├── stocktake_line_view.rs
    └── stocktake_view.rs
```

## Engine tree

```text
src/engine/
├── mod.rs
├── cafe/            facade, area services, composed sale
│   ├── mod.rs
│   └── sell.rs
├── catalog.rs
├── contacts.rs
├── convert/         boundary conversions, one package per file
│   ├── mod.rs
│   ├── catalog.rs
│   ├── contacts.rs
│   ├── kitchen.rs
│   ├── order.rs
│   ├── order_views.rs
│   ├── outlets.rs
│   ├── errors/      dependency failures, one package per file
│   │   ├── mod.rs
│   │   ├── backend.rs
│   │   ├── contacts.rs
│   │   ├── kitchen.rs
│   │   ├── ledger.rs
│   │   ├── order.rs
│   │   ├── outlet.rs
│   │   ├── procurement.rs
│   │   └── recipes.rs
├── kitchen/         recipes and batches, by concern
│   ├── mod.rs
│   ├── batch.rs
│   └── recipe.rs
├── loyalty.rs
├── operations/      cross-domain tasks by task
│   ├── mod.rs
│   ├── close_day.rs
│   ├── day_totals.rs
│   ├── onboard.rs
│   ├── reconcile.rs
│   └── stocktake/
│       ├── mod.rs
│       ├── close.rs
│       ├── ledger.rs
│       ├── open.rs
│       └── view.rs
├── orders/          the order surface, by concern
│   ├── mod.rs
│   ├── draft.rs
│   ├── lifecycle.rs
│   ├── lookup.rs
│   └── payment.rs
├── outlets.rs
├── procurement/     purchase orders and receiving, by concern
│   ├── mod.rs
│   ├── draft.rs
│   └── receiving.rs
└── reports/         read models and snapshots, by concern
    ├── mod.rs
    ├── snapshot.rs
    └── summary.rs
```

## Decision: events after commit

Domain packages dispatch their own events after the write commits (`ItemCreated`,
`ShiftClosed`, and so on). `matchalatte` dispatches its own events only for the
cross-domain tasks it owns: `DayClosed`, `StocktakeClosed`,
`ReconciliationCompleted`, `ReportSnapshotWritten`, and `OnboardingCompleted`
(`src/events.rs`). Each fires after the operation's transaction commits and
only when the operation recorded a new row, so an idempotent replay dispatches
nothing. Payloads are contract views. Domain events for orders, stock, and
shifts stay with their owning packages and are not re-emitted here; a consumer
that needs an order or stock notification listens to the owner event.

## Placement rules

- One file holds one declaration: one struct, one enum, one type alias, or the
  typed-ID macro table. A file never holds two declarations.
- Every enum is a file under `src/structs/enums/<enum>.rs`, whatever resource it
  belongs to.
- A resource with one struct is a single file (`src/structs/item_view.rs`). A resource with
  more than one struct is a directory with one struct per file and a `src/structs/mod.rs`
  that declares and re-exports.
- One file holds one implementation, not a fixed number of lines. A single coherent
  block (one struct with its impl, one enum, one function) stays in one file even
  above 100 lines.
- Split a file when it holds more than one implementation: a second struct, enum,
  function, or unrelated block starts a new file. Never cut one implementation at an
  arbitrary line.
- A contract file holds no operation. Use cases stay in `src/engine/`, owned
  tables in `src/models/`, and package wiring in `src/provider.rs`.
- The engine follows the same rule: one implementation per file. A surface with
  several concerns is a directory named after it (`orders/`, `reports/`), and a
  task with several steps is a directory (`operations/stocktake/`).
