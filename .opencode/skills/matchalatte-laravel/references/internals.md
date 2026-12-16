# Internals

Implementation map for `matchalatte-laravel` 0.2.8 (`de42b1e`). The full contract
tree and placement rules live in [docs/architecture.md](../../../../docs/architecture.md).

## Module map

```text
src/
├── lib.rs                     public re-exports only
├── provider.rs                register() plus MatchalatteServiceProvider
├── config.rs                  MatchalatteConfig (MATCHALATTE_*)
├── structs/                   the public contract: ids, enums, inputs, views, CafeError
├── engine/
│   ├── cafe.rs                facade, sub-services, composed sell, singleton
│   ├── orders.rs              thin surface over the cashier
│   ├── catalog.rs             item writes and lookup through Catalog
│   ├── contacts.rs            contact create and find through Contacts
│   ├── kitchen.rs             produce and complete through Kitchen
│   ├── procurement.rs         receive through Procurement
│   ├── outlets.rs             close_shift through Outlets
│   ├── loyalty.rs             expire through Loyalty
│   ├── reports.rs             sales summary and snapshots
│   ├── operations/            onboard, close_day, stocktake, reconcile
│   └── convert/               record-to-view mapping and error classification (private)
└── models/                    operational rows: day_close, stocktake, stocktake_line,
                              reconciliation, reconciliation_finding, report_snapshot,
                              onboarding_run
```

## Core flows

### sell

Opens the order through the cashier, adds each `SaleLine` (with its optional
variant), confirms with the derived key `matchalatte:order:<id>:confirm`, pays with
the caller's `NewPayment`, and optionally fulfills with the derived
`matchalatte:order:<id>:fulfill` key. `Cafe` writes no order state itself.

### Orders

Every method converts the contract input into the cashier's input, calls the
cashier, and maps the returned record into a contract view. Failures are mapped by
`order_error` into `CafeError` variants.

### close_day

Rejects a malformed business date, returns the stored close for a repeated key,
rejects a second close for the same outlet and date, reads each shift once
(deduplicated), skips draft and void orders, sums payments excluding void ones and
refunds that are done, and expects cash from captured cash payments minus cash
refunds. The row is written in its own transaction.

### open_stocktake and close_stocktake

Opening validates non-empty, unique, non-negative counts, rejects a second open
session at the outlet, reads expected quantities from the ledger balance of each
item's ledger key at `outlet:<outlet_key>`, and writes the session and its lines in
one transaction. Closing posts each non-zero variance through `Ledger::apply` with
keys `matchalatte:stocktake:<session>:line:<key>:<line>` inside one transaction and
then marks the session closed. Closing a closed session returns it unchanged.

### reconcile

Collects findings over the deduplicated shifts: a paid total that differs from the
grand total (`payment_mismatch`), a sold item the catalogue does not know
(`missing_item`), and a stocked item with no ledger balance at the outlet
(`missing_ledger_account`). The run and its findings are written in one transaction;
the same key returns the stored run and findings without recomputation.

### onboard_outlet

Returns the stored run for a repeated key, rejects a second run for the same
outlet, creates the outlet and first register through the outlet package, then
records the run in one transaction. The catalog and recipe seeding the plan
mentions is not part of the 0.2.8 input.

### snapshot

Reads the deduplicated shifts once, aggregates non-draft, non-void orders, and
writes one immutable row per key. A repeated key returns the first snapshot.

### Consumer surface additions

`Catalog` writes map the contract inputs onto the catalogue package inputs and
back through views. `Contacts` maps onto the contact package. `Outlets::open_shift`
maps `NewShift` onto the outlet package input. `Procurement::create_purchase_order`
and `order_purchase_order` load the order lines after the write so the view is
complete. `Kitchen::create_recipe` builds the recipe package input with a fixed
10000 yield and no variant restriction. Contact and recipe failures are classified
by `contacts_error` and `recipes_error` in `convert/errors/`.

### Error mapping

`src/engine/convert/errors/` holds one classifier per owner (orders, kitchen,
procurement, outlets, ledger) plus backend fallbacks for catalogue, loyalty, and
database failures. Record mapping lives in `src/engine/convert/catalog.rs`, `src/engine/convert/kitchen.rs`,
`src/engine/convert/order.rs`, `src/engine/convert/order_views.rs`, and `src/engine/convert/outlets.rs`.

## Invariants

- No dependency type appears in a public signature; conversion happens only in
  `engine/convert/`.
- Operational rows never copy order, stock, or catalogue records.
- Repeated shift IDs never double-count orders in day close, reconciliation, or
  snapshots.
- Variances post once: a retried stocktake close is a read, not a second posting.
