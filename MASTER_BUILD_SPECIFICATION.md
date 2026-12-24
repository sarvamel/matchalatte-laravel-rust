# MASTER BUILD SPECIFICATION: matchalatte-laravel

Status: consolidated specification rebuilt 2026-12-16 from the former
`PLAN.md` (design archive, merged into Appendix C of this file on 2026-12-16
and then dropped as a separate file), `docs/specification.md` (shipped
contract at 0.2.8), the current implementation, and the operator feature
decisions of 2026-12-16. This file is the single product specification and
design archive for the next development cycle. Where Appendix C reproduces
older design text and sections 1 to 16 disagree, sections 1 to 16 govern.

Release hold: the operator instructed on 2026-12-16 not to release yet. No
version bump, tag, or publish is authorized by this document.

Status markers used below:

- **Implemented (0.2.8)**: exists in the published crate and is covered by tests.
- **Specified next**: approved by the operator on 2026-12-16, not yet implemented.
- **Open decision**: explicitly undecided; implementation must not invent an
  answer before the decision is recorded here.

## 1. Project identity

| Item | Value |
| --- | --- |
| Project | `matchalatte-laravel`, the core café backend engine |
| Repository | `sarvamel/matchalatte-laravel-rust` |
| Domain | Coffee shop back office: catalogue, kitchen production, purchasing, outlets and shifts, loyalty, orders and cashier, and cross-domain operational tasks |
| Purpose | Compose ten smaller sarvamel packages into one consumer contract, `Cafe`, so a consumer application can build a complete café management system without importing any lower package |
| Baseline release | 0.2.8, published on crates.io (tag `v0.2.8`, 2026-12-15) |
| Consumers | Café applications built in separate consumer projects (POS, admin, reports) |

`matchalatte` is a library crate, not an application. It starts from the
`everything-laravel-rust` package template shape: `laravel-rust` dependency,
`ServiceProvider`, migrations, and a `playground/` integration application
that registers every provider.

## 2. Product boundary: can and cannot

### 2.1 What matchalatte can do (Implemented, 0.2.8)

- Register every domain package provider in dependency order, then its own
  provider (`register(providers)` plus `MatchalatteServiceProvider`).
- Expose every consumer operation through `Cafe` or one of its sub-services
  (`orders`, `catalog`, `contacts`, `kitchen`, `procurement`, `outlets`,
  `loyalty`, `operations`, `reports`) using only matchalatte-owned DTOs, typed
  IDs, views, enums, and errors.
- Compose one-call sales: `Cafe::sell` runs open, add lines, confirm, pay, and
  optional fulfill by calling the cashier that owns order state.
- Run cross-domain operational tasks that no lower package owns: outlet
  onboarding, day close, stocktake open/close, reconciliation, and report
  snapshots, persisting only operational state in its own seven tables.
- Apply `reservation_mode` (`none` or `claim`) and `order_hold_minutes` from
  configuration to the cashier.
- Earn loyalty points at full payment when `points_per_100_minor` is set above
  `0` (section 8.1).

### 2.2 What matchalatte cannot do

By design (locked decisions consolidated in sections 1 and 2):

- No HTTP routes or controllers, no Inertia/React/Vite/UI, no auth, sessions,
  login, roles, or authorization middleware. The consumer project owns all of
  these, including mapping `CafeError` to HTTP statuses and checking outlet
  access before calling a use case.
- No schedule or queue ownership: consumers call `loyalty().expire()` and
  snapshot operations on their own clock, and wrap heavy work (receipt
  rendering) in their own jobs.
- No storage of stock balances, money, orders, prices, or recipes of its own:
  quantity truth lives in `jambubiji`, order state in `lecibangkok`, catalogue
  and prices in `nanasmadu`. Matchalatte writes lower-owned state only through
  the owning package service, and never through a cross-package foreign key.
- No audit-actor recording: which staff contact acted is consumer table data.
- No currency exchange: one order carries one currency.

### 2.3 Specified next boundary changes

The operator approved on 2026-12-16 that four current boundaries open up in
the next cycle. They remain composition-only (no HTTP/auth/UI moves into this
repository):

1. Loyalty earning becomes configurable (section 8.1).
2. Money configuration is applied, not merely stored (section 8.2).
3. Period-based reporting and the `open_orders`, `sales_daily`, and
   `low_stock` calls from the former PLAN section 12.5 are added (section 8.3).
4. Matchalatte defines its own after-commit events, and the database enforces
   one open stocktake per outlet (section 8.4).

`Cafe::sell` semantics are not part of this approval; see the open decision in
section 12.

## 3. Technology stack

| Layer | Choice |
| --- | --- |
| Language / edition / MSRV | Rust 2024 edition, `rust-version = "1.99"` |
| Framework | `laravel-rust` 0.3.0, features `database` in the library; drivers are opt-in features (`sqlite`, `postgres`, `mysql`) that forward to `laravel-rust` driver features |
| Driver neutrality | The package never selects the application driver; the application enables its driver on its own `laravel-rust` dependency. `sqlite` exists in dev-dependencies for tests and as docs.rs metadata only |
| Money and quantity | Integer minor units for money (never float), integer base units for ledger quantity; rational conversion factors live in the owning packages |
| Testing | `laravel::test` with `refresh_database`, SQLite in memory locally, PostgreSQL/MySQL service containers in CI via `TEST_DATABASE_URL` |
| Gates | Section 14 of this specification |

## 4. Architecture and ownership

### 4.1 Task ownership (locked ADR)

A task lives in the package that owns the state and invariants it mutates.
Lower packages may orchestrate lower packages inside their own domain (the
cashier composes kitchen, ledger, outlets, loyalty, and discounts because a
sale is order domain). Matchalatte owns only:

- the public contract: DTOs, typed IDs, enums, views, errors, and (specified
  next) events;
- cross-domain tasks with no single lower owner: onboarding, day close,
  stocktake, reconciliation, report snapshots;
- the operational state those tasks create, in `matchalatte_*` tables;
- composition of owner tasks into longer flows (`sell`), calling the owner API
  at every step;
- provider registration, configuration wiring, its own migrations, and the
  transaction boundaries of its own cross-domain writes.

Matchalatte must not absorb a task whose state lives below, duplicate a lower
record in its tables, or expose a dependency module, type, or error in its
public API. The decision test for any new task, applied in order: which
package owns the mutated state; if two or more sibling domains with no single
owner, or a cross-domain read/report, it belongs to matchalatte; if moving it
up would separate an invariant from its state, it stays below.

### 4.2 Dependency direction

Dependencies point downward only. A lower package must not name, import, link
to, or document any package above it; only the consumer names its
dependencies. There are no cycles and no cross-package database foreign keys:
references are opaque indexed IDs or stable keys resolved through the owner
service.

### 4.3 Public contract rule

Every identifier, input, view, enum, and error a caller sees is owned by this
crate (`src/structs/`). Converters in `src/engine/convert/` map lower-package
values and errors at the boundary. One declaration per contract file; every
enum lives in `src/structs/enums/`; one implementation per engine file, split
by implementation rather than line count.

## 5. Dependencies

Direct dependencies of `matchalatte-laravel` 0.2.8 (registry versions, no
`path` in the publishable manifest):

| Package | Role in one line |
| --- | --- |
| `salakbali-laravel` | Unified contacts: customers, suppliers, staff |
| `nanasmadu-laravel` | Item master, catalogue, variants, modifiers, prices |
| `pisangambon-laravel` | Versioned recipes and explosion |
| `manggagedong-laravel` | Kitchen batches and per-line fulfillment consumption |
| `jeruknipis-laravel` | Outlets, registers, shifts, drawer cash |
| `sirsakratu-laravel` | Purchase orders, receipts, bills |
| `markisaungu-laravel` | Loyalty members, tiers, point entries |
| `lecibangkok-laravel` | Orders and cashier state machine (pay, fulfill, refund) |
| `jambubiji-laravel` | Stock quantity ledger: balances, claims, movements |
| `nanasmuda-laravel` | Coupon and discount engine |

Framework and utility: `laravel-rust` 0.3.0 (`database`), `serde`, `thiserror`.

Transitive layer-0 kernels `dukupalembang` (money primitives) and
`sawomatang` remain in the graph through the packages above; matchalatte no
longer depends on them directly (they were declared but unused, removed in
the audit fix cycle). Each package is a separate Cargo project under
`/root/project/<name>-laravel-rust`; local work against checkouts uses a
temporary uncommitted `[patch.crates-io]`.

## 6. Feature specification (implemented surface)

### 6.1 Orders and composed sale

Implemented: open an order, add lines (with variant and modifiers resolved by
the catalogue owner), apply coupon, confirm, pay, fulfill, refund, void,
totals, and lookups through `orders()`. Order transitions are executed by
`lecibangkok`; matchalatte performs no order transition itself. `sell()`
composes open, lines, confirm, pay, and optional fulfill in one call.

Invariants: line and order currency must match the outlet currency; discount
allocation follows the former PLAN section 10 (subtotal, discount allocated pro-rata with
largest-remainder rounding, service charge on the discounted subtotal, tax on
discounted subtotal plus service, one rounding pass, grand total); coupon and
manual discounts are not combined in phase 1; payable totals never go
negative from discounting.

### 6.2 Catalogue

Implemented: create items, products, variants, and prices; find items through
`catalog()`. Price resolution, price-window validity, modifier groups, and
ledger-key rules belong to `nanasmadu` (most-specific price first; an item's
key and ledger key are immutable once movements exist; `prepared` and
`service` items carry no ledger key).

### 6.3 Contacts

Implemented: create and find staff, supplier, and customer contacts through
`contacts()`. One unified contact table; email is unique per kind, not
globally; deactivation uses `active = false` instead of deletion.

### 6.4 Kitchen

Implemented: create and activate recipe versions; plan, start, and complete
production batches through `kitchen()`. Recipe explosion (waste and yield
factors, modifier effects, sub-recipes, cycle rejection, maximum depth 8)
belongs to `pisangambon`; batch completion writes ingredient-out and output-in
ledger movements through `jambubiji` and stores no stock balance in kitchen
tables.

### 6.5 Procurement

Implemented: create purchase orders, order them, and receive deliveries
through `procurement()`. Receiving accepts only `ordered` or `partial`
purchase orders, never accepts more than the remaining line quantity, writes
accepted quantities as positive ledger movements, and never stocks rejected
quantities. Receipt line unit cost is the cost-of-goods source, not a sale
price.

### 6.6 Outlets and shifts

Implemented: open a shift and close a shift with counted cash through
`outlets()`. One open shift per register, expected cash equals opening float
plus cash movements, difference equals counted minus expected. Closing with
unpaid orders is blocked by the cashier before the outlet call, because the
outlet package must not depend upward.

### 6.7 Loyalty

Implemented (partial): `loyalty().expire()` expires point entries past their
deadline. Earning follows `MATCHALATTE_POINTS_PER_100_MINOR` (section 8.1); the
default `0` keeps it disabled. Points are
integers, not money; the member balance is a cache and the entry ledger is
truth; tier derives from lifetime earned total.

### 6.8 Cross-domain operations

Implemented: `onboard_outlet` (creates outlet and first register through their
owner, then writes the run row), `close_day`, `open_stocktake`,
`close_stocktake` (posts each variance once through the ledger),
`reconcile` (immutable findings written with the run, never recomputed), and
report snapshots (immutable, first write wins per key). Repeated shift IDs in
day close, reconcile, and snapshot inputs are read once per run. Each completed
task dispatches its event after the write commits (section 8.4); idempotent
replays dispatch nothing.

### 6.9 Reports

Implemented: `sales_summary` over an explicit order list and immutable report
snapshots. Specified next: period-based and schedule-oriented reporting
(section 8.3).

## 7. Main business flows

1. **Receive goods**: create purchase order, order it, receive against it;
   accepted quantities enter the ledger, rejected quantities never stock.
2. **Produce a batch**: plan against a recipe version, start, complete;
   ingredients leave stock and finished output enters stock, each movement
   recorded for audit.
3. **Sell**: open, add lines, resolve prices, optional coupon, confirm,
   optional stock claim, pay, fulfill (prepared items consume kitchen
   fulfillment; stocked items deduct ledger quantity; service items move no
   stock), loyalty effects per section 8.1.
4. **Refund**: reverse fulfillment effects in the owning packages (kitchen
   reversal or positive stock movement, coupon revocation, loyalty reversal,
   cash recording for cash payments).
5. **Close shift**: refuse while unpaid orders remain, then record counted
   cash against expected cash.
6. **Close day**: aggregate the listed shifts once each, compute expected
   cash, store one immutable close per outlet and business date.
7. **Stocktake**: open a session, count items, close once; variances post to
   the ledger exactly once per session and close key.
8. **Reconcile**: compare order totals, catalogue knowledge, and ledger
   balances for the run scope; store findings immutably with the run.
9. **Onboard outlet**: create outlet and register through the owner, then
   record the run. This flow is not atomic (see section 11).

## 8. Specified next features (approved 2026-12-16; 8.1 and 8.4 implemented, 8.2 and 8.3 parked pending owner surfaces)

### 8.1 Loyalty earning becomes configurable

Implemented: `MATCHALATTE_POINTS_PER_100_MINOR` exists on `MatchalatteConfig`,
`Cafe::with_config` threads it into `CashierConfig`, and negative values are
rejected with `CafeError::InvalidConfig`. Earning itself happens in the
cashier at full payment; a refund reverses it through the owner flow.

Requirement: the cashier earning rate is driven by matchalatte configuration
instead of the hardcoded zero in `Cafe::with_config`.

- New configuration key `points_per_100_minor` (env
  `MATCHALATTE_POINTS_PER_100_MINOR`), threaded into the cashier config built
  by `Cafe::with_config`. Negative values are rejected with
  `CafeError::InvalidConfig`.
- Default remains `0` until the operator sets a rate, preserving 0.2.8
  behavior; earning is then active at full payment through the cashier owner
  flow, and refund reversal follows the existing owner behavior.
- No change to expiry, tiers, balances, or points-as-integers rules.
- Tests: rate 0 earns nothing (current behavior), a positive rate earns on
  sell/fulfill through `Cafe`, refund reverses the earning.

### 8.2 Money configuration is applied

Requirement: `currency`, `tax_rate_bps`, `service_charge_bps`, and `rounding`
stop being stored-only fields. Orders priced through `Cafe` must honor them,
subject to owner precedence (outlet defaults, product overrides, and the
cashier calculation order in section 6.1).

- `Cafe::with_config` applies the four values when building the cashier (and
  through outlet defaults where the owner surface requires it). Values
  outside the owner-accepted ranges are rejected with
  `CafeError::InvalidConfig` at construction, never silently stored.

Decided 2026-12-24 after an owner-surface probe (closes the prerequisite in
section 12 item 2):

- **Rounding is the cashier-owned value.** The `dukupalembang` kernel already
  supports every rounding mode; the single hardcode is `HalfUp` in the
  `lecibangkok` bps helper, and `CashierConfig` carries no rounding selection.
  `lecibangkok` gains that selection first (published before matchalatte uses
  it); matchalatte then parses `MATCHALATTE_ROUNDING` and rejects unknown
  names with `CafeError::InvalidConfig`.
- **Tax, service charge, and currency stay outlet-owned.** `jeruknipis`
  outlets already store all three values, and the cashier already applies the
  outlet rates when totalling an order. The matchalatte configuration values
  therefore apply only as the defaults used when matchalatte creates an
  outlet (onboarding); explicit onboarding input wins over configuration, and
  configuration never rewrites an existing outlet row.
- One currency per order stands: price currency must equal outlet currency
  and payment currency must equal order currency; no conversion is introduced.
- Prerequisite: implementation must first verify the `lecibangkok` and
  `jeruknipis` configuration surfaces. If an owner cannot accept a value,
  revise and publish that lower package first; matchalatte must not duplicate
  tax or rounding logic to work around it.
- Tests: configured tax and service charge change order totals; inclusive and
  exclusive tax modes keep working; wrong-currency price or payment is
  rejected; rounding differences remain explainable in totals.

### 8.3 Period reporting and schedule-oriented calls

Requirement: the three calls named in the former PLAN section 12.5 plus real period
reads.

- `Orders::open_orders(outlet_id)` returns the outlet's not-yet-paid orders
  (statuses `draft` and `confirmed`) as contract views. The cashier has no
  by-outlet open-order query today (only a per-shift list), so `lecibangkok`
  gains it first and is published before matchalatte builds on it.
- `Reports::sales_daily(outlet_id, business_date)` aggregates one outlet-local
  calendar date's sales into a daily summary view. Decided 2026-12-24
  (closes section 12 item 4): orders are matched by `paid_at`; orders that
  were never paid do not count as sales. The business date is read in the
  outlet's own IANA timezone (owner data on the `jeruknipis` outlet), which
  is why the call gains the outlet parameter — a bare calendar date has no
  single meaning across outlets in different timezones.
- `Reports::low_stock()` lists stocked items whose ledger balance is at or
  below their item threshold. The threshold is per-item owner data in
  `nanasmadu`; no threshold field exists today, so `nanasmadu` gains it first
  and is published before matchalatte builds on it. Items without a threshold
  are never reported as low.
- Period reads become functional: `snapshot` and `reconcile` honor
  `period_start`/`period_end` as an inclusive `paid_at` timestamp filter in
  addition to explicit shift IDs. When both are supplied, the period bounds
  the orders read from those shifts (intersection); repeated shift IDs still
  count once.
- Tests: daily summary matches a hand-built fixture day, low-stock respects
  thresholds and ignores prepared/service items, period filtering excludes
  out-of-range orders, and shift-only behavior is unchanged when no period
  filter is supplied.

### 8.4 Own events and database-enforced single open stocktake

Implemented: `src/events.rs` defines the five events with contract-view
payloads. Each dispatching operation fires its event after its transaction
commits and only when it recorded a new row, so idempotent replays and
rejected operations dispatch nothing. One open stocktake per outlet is
enforced by migration
`2027_01_10_001100_matchalatte_enforce_one_open_stocktake`: a generated stored
column holds the outlet key only while the session is open (NULL afterwards)
under a unique index, on every driver. The schema builder has no partial-index
`where`, so the generated column serves SQLite, PostgreSQL, and MySQL alike
instead of the partial-index/generated-column split originally written here.
The service-level check still runs first; a lost insert race maps to
`CafeError::Conflict`. Closing claims the session with a conditional
`open -> closed` update inside the transaction, so concurrent closes post
the variance and dispatch `StocktakeClosed` exactly once; the loser returns
the closed session unchanged.

Requirement: two hardening features.

- Events: matchalatte dispatches its own after-commit events for its
  cross-domain tasks: `DayClosed`, `StocktakeClosed`,
  `ReconciliationCompleted`, `ReportSnapshotWritten`, and
  `OnboardingCompleted`. Payloads carry only matchalatte views and typed IDs.
  Events fire after the owning transaction commits; domain events for orders,
  stock, and shifts keep coming from their owning packages and are not
  re-emitted.
- One open stocktake per outlet is enforced by the database, not only by a
  query check: a partial unique index on supported drivers
  (SQLite/PostgreSQL) and an equivalent generated-column unique key on MySQL,
  added by a new forward migration. The shipped bundled migration is not
  edited (boundary D-009 in `docs/compatibility.md`). A concurrent second open
  fails and maps to `CafeError::Conflict`.
- Tests: each event fires exactly once per successful operation and not on
  failure or idempotent replay; two parallel opens on PostgreSQL yield exactly
  one session.

## 9. Data model

### 9.1 Own operational tables

All tables are prefixed `matchalatte_`. Cross-package references are opaque
indexed IDs or stable string keys with no foreign key; the only foreign keys
are inside this schema, with cascade from lines/findings to their run.

| Table | Purpose and key columns | Invariants |
| --- | --- | --- |
| `matchalatte_day_closes` | One row per close: unique `key`, `outlet_key`, `business_date`, money totals, `status`, `closed_at` | Unique `(outlet_key, business_date)`; idempotent by key |
| `matchalatte_stocktakes` | Session: unique `key`, `outlet_key`, `status` (`open`/`closed`), opened/closed timestamps | Specified next: database-enforced single open session per outlet (8.4) |
| `matchalatte_stocktake_lines` | Per counted item: expected, counted, difference quantities | Belongs to a stocktake (cascade); `item_id` is an opaque reference |
| `matchalatte_reconciliations` | Run: unique `key`, `outlet_key`, `period_start`, `period_end`, `sources`, `finding_count`, `status` | Immutable per key; findings written with the run |
| `matchalatte_reconciliation_findings` | One disagreement: `kind`, opaque `reference` | Unique `(reconciliation_id, kind, reference)`; cascade with run |
| `matchalatte_report_snapshots` | Immutable aggregate: unique `key`, `report`, optional `outlet_key`, period, order/money aggregates, `created_at` only | First write wins per key; no updates |
| `matchalatte_onboarding_runs` | Run: unique `key` and `outlet_key`, opaque `outlet_id`/`register_id`, `step`, `status`, timestamps | One run per outlet; replay returns the stored run |

### 9.2 Lower-owned state (never copied here)

Contacts (`salakbali_contacts`); items, products, variants, modifiers, prices
(`nanasmadu_*`); recipes and lines (`pisangambon_*`); batches and fulfillments
(`manggagedong_*`, deliberately balance-free); outlets, registers, shifts,
cash (`jeruknipis_*`); purchase orders, receipts, bills (`sirsakratu_*`);
loyalty tiers, members, point entries (`markisaungu_*`); orders, lines,
payments, refunds, discounts, events (`lecibangkok_*`); balances, claims,
movements (`jambubiji_*`); coupons and redemptions (`nanasmuda_*`). Read
access goes through owner services and contract converters only.

### 9.3 Data rules

Money is integer minor units plus a currency column; quantities are integer
base units. Unique business keys are strings with unique indexes. Mutable
tables carry `created_at` and `updated_at`; immutable snapshots carry
`created_at` only. No JSON for filterable data. Consumer framework tables
(`users`, sessions, jobs) are never package tables. A table needed by two
packages belongs to the lower one.

## 10. Configuration

`MatchalatteConfig` is read from `MATCHALATTE_*` environment variables.

| Key | Default | Applied today | After section 8 |
| --- | --- | --- | --- |
| `MATCHALATTE_CURRENCY` | `IDR` | Stored only | Onboarding default only (8.2, decided 2026-12-24) |
| `MATCHALATTE_TAX_RATE_BPS` | `1100` | Stored only | Onboarding default only (8.2, decided 2026-12-24) |
| `MATCHALATTE_SERVICE_CHARGE_BPS` | `0` | Stored only | Onboarding default only (8.2, decided 2026-12-24) |
| `MATCHALATTE_ROUNDING` | `half_up` | Stored only | Applied via cashier config (8.2, decided 2026-12-24) |
| `MATCHALATTE_RESERVATION_MODE` | `none` | Applied (`none` or `claim`; other values rejected) | Unchanged |
| `MATCHALATTE_ORDER_HOLD_MINUTES` | `15` | Applied (clamped to one day, converted to seconds) | Unchanged |
| `MATCHALATTE_POINTS_PER_100_MINOR` | `0` | Applied; negative values rejected with `InvalidConfig` | Unchanged |

## 11. Known boundaries and limitations

- `sell` is a composition, not one transaction: if a later step fails, the
  already opened order remains. Its semantics are an open decision (section 12).
- Onboarding is not atomic: outlet and register are created through their
  owner before the run row is written; a failure writing the run does not
  undo either row.
- Reconciliation and snapshot periods are stored labels until section 8.3
  lands; reads currently use explicit shift IDs.
- Boundary D-009: the shipped migration creating six operational tables in
  one migration can leave a partial schema if a MySQL DDL step fails partway,
  because MySQL commits DDL implicitly. The migration is published and is not
  edited; any split is a future version decision.
- Money configuration is stored-only until section 8.2 lands (decided
  2026-12-24: rounding will thread into the cashier configuration; tax,
  service charge, and currency will apply only as onboarding defaults, since
  the outlet row stays the owner of the applied rates). Loyalty earning
  is off unless `MATCHALATTE_POINTS_PER_100_MINOR` is set above `0`.
- `Cafe` has no direct open-shift method; shifts open through
  `outlets().open_shift`.
- One order carries one currency; there is no exchange-rate conversion.

## 12. Open decisions

1. **`sell` semantics (deferred by operator, 2026-12-16).** Candidates:
   keep documented non-atomic composition (retry via `NewPayment::key` or
   manual steps); require a payment idempotency key in `SaleInput`
   (breaking); or add compensating rollback steps (saga, still not atomic).
   Interim behavior remains the 0.2.8 behavior documented in section 11. No
   sell change may be implemented until this decision is recorded here.
2. **Money-config owner surfaces.** Closed 2026-12-24 by owner-surface probe:
   `jeruknipis` outlets already store and the cashier already applies
   currency, tax, and service values; the `dukupalembang` kernel already
   supports every rounding mode, with `HalfUp` hardcoded in the single
   `lecibangkok` bps helper and no rounding selection on `CashierConfig`.
   Decision recorded in section 8.2.
3. **`low_stock` threshold source.** Decided 2026-12-24: per-item threshold
   in `nanasmadu` is the source. No threshold field exists today, so the
   lower package gains it first and is published before matchalatte uses it
   (8.3).
4. **Period timestamp semantics.** Decided 2026-12-24: a business day is read
   from `paid_at` in the outlet's IANA timezone; `sales_daily` therefore
   takes an outlet parameter, and period filters bound `paid_at` inclusively
   (8.3).
5. **Next release version.** Typed-ID changes already merged are breaking for
   callers passing raw `i64`; per PLAN versioning a breaking change raises
   the minor during 0.x. The version number is an operator decision at
   release time, under the release hold below.
6. **AGENTS.md path wording (C1).** The target `AGENTS.md` still describes
   sibling dependencies as path dependencies while the manifest uses registry
   versions. Operator deferred this decision on 2026-12-16; the manifest
   behavior stands and the text is to be reconciled in a later change.

## 13. Conventions

- Locked decisions from the former PLAN section 2 stand: Laravel for Rust ecosystem by
  default, full package-name prefixes for tables/keys/indexes, integer money,
  separate Cargo project per package, opaque functional type names with stem
  package names.
- One implementation per file; one model per file; every contract enum under
  `src/structs/enums/`; module roots only declare and re-export.
- Migrations are forward-only: never edit a shipped migration, add a new one.
  Reference columns crossing packages are opaque and indexed, never foreign
  keys.
- Compiler warnings are fixed, never silenced with `allow` or lint lowering.
- Work happens on typed branches (`feat/`, `fix/`, `docs/`, and peers), never
  directly on `main`; commits are short, English, and verb-prefixed.
- The capability index row in the manifesting pack
  (`packs/laravel-rust/12-project-specific/package-index.md`) is updated in
  the same change whenever function, version, pin, dependencies, or provider
  changes.

## 14. Quality gates

A change is done only when the gates in `AGENTS.md` section 5 pass:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
RUST_MIN_STACK=16777216 cargo test --workspace --features sqlite
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
```

Database-touching changes also run the PostgreSQL and MySQL suites (CI service
containers or `just test-pg` / `just test-mysql`). New-feature work in
section 8 must add tests at the boundaries named in each subsection. Reports
state which gates ran and which did not.

## 15. Release

Publishing is topological, bottom of the graph first, with `matchalatte`
last, following the former PLAN section 15.2. Prerequisites per crate: lower crates
available on crates.io, dry run green, README/LICENSE/CHANGELOG present, no
path dependencies in the published manifest. Publishing, tagging, and GitHub
releases require explicit operator confirmation for the exact crate and
version; a dry run is a gate, never authorization.

Current status: **release hold** (operator instruction, 2026-12-16: do not
release yet, much work remains). This specification is the work program for
that remaining work. Partial exception decided 2026-12-24: publishing a
lower package that section 8.2 or 8.3 needs (`lecibangkok`, `nanasmadu`) is
authorized crate by crate, each with explicit operator confirmation of the
exact crate and version; the hold otherwise stands, and this exception does
not publish `matchalatte` itself.

## 16. Definition of done

A feature in section 8 is done when:

- implementation passes every gate in section 14, including PostgreSQL and
  MySQL runs for persistence changes;
- the dependency rules in sections 4 and 5 hold (no upward knowledge, no
  public dependency types, no cross-package foreign keys);
- every new behavior has tests at the boundaries named in its subsection;
- `docs/specification.md`, README, CHANGELOG, and the usage skill are updated
  in the same change;
- the tracing table in Appendix B still maps, or is updated in the same change.

The full next cycle is done when sections 8.1 to 8.4 are implemented, the
`sell` decision in section 12 is recorded and reflected in code and docs, and
the operator lifts the release hold.

## Appendix A. Locked decisions carried forward

From the former PLAN section 2: Laravel for Rust ecosystem by default; `jambubiji` is
the quantity kernel and `nanasmuda` the only discount engine; full
package-name prefixes; task ownership follows state ownership; matchalatte
owns only cross-domain operational state; public API is matchalatte-owned
DTOs, IDs, enums, errors, and events without dependency types; SQLite for
tests with PostgreSQL/MySQL for CI and production; integer minor-unit money;
one Cargo project per package; topological staged publishing after gates;
fruit-stem crate names that do not imply function; backend scope excludes UI
and authorization; every consumer operation goes through the `Cafe` API.

## Appendix B. Traceability to the former PLAN.md

| This specification | Former PLAN.md origin |
| --- | --- |
| Sections 1, 2 | Sections 1, 2, 12 |
| Section 4 | Section 3, including ADR 3.1.1 |
| Section 5 | Section 5 (amended: direct dependencies are the ten registry crates after the audit cleanup) |
| Section 6 | Section 7, Section 9, `docs/specification.md` public contract |
| Section 7 | Section 9 |
| Section 8.1 to 8.4 | Operator decisions 2026-12-16 (features previously listed as boundaries in `docs/specification.md` section "Known boundaries at 0.2.8") |
| Section 9 | Sections 7.11, 8, 20 and the shipped migrations |
| Section 10 | `src/config.rs` plus section 8 approvals |
| Section 11 | `docs/specification.md` known boundaries, compatibility D-009 |
| Section 12 | Section 17 open questions, audit decisions C1 and sell deferral |
| Section 13 | Sections 2, 4, 8, 13 |
| Section 14 | Section 14, `AGENTS.md` section 5 |
| Section 15 | Section 15.2 |
| Section 16 | Section 18 |
| Section 9 (lower-owned state detail) | Appendix C.1 (former PLAN section 7) |
| Conventions (layout detail) | Appendix C.2 (former PLAN section 13) |
| Section 14 (test detail) | Appendix C.3 (former PLAN section 14) |
| Risks and open questions (history) | Appendix C.4 and C.5 (former PLAN sections 16 and 17) |
| API examples and table list | Appendix C.6 and C.7 (former PLAN sections 19 and 20) |

## Appendix C. Design archive annexes (merged from PLAN.md)

The annexes below reproduce the detailed sections of the former `PLAN.md`
verbatim, with two exceptions: the section 13 dependency snippet was updated
from path dependencies to the registry form the crates use today, and section
numbering is retained so internal cross-references (for example "bagian 7.11")
keep resolving. Annex text is the historical design record as written,
including status tables and risks that later sections of this specification
have since superseded; where an annex and sections 1 to 16 disagree, sections
1 to 16 govern.

### C.1 Former PLAN section 7: package detail

## 7. Rincian package

### 7.1 `dukupalembang-laravel` — uang

Tidak punya tabel domain. Package tetap package `laravel-rust` turunan
`everything-laravel-rust`: mempertahankan `ServiceProvider`, dependency `laravel-rust`,
dan `playground/`, dengan migrasi kosong.

Tipe:

- `Currency { code, exponent }`
- `Money { amount, currency }`
- `TaxRate { basis_points }` — 11% = 1100
- `Rounding` — `HalfUp`, `HalfEven`, `Down`, `Up`
- `TaxMode` — `Inclusive`, `Exclusive`
- `Allocation` — hasil pembagian diskon per baris

Operasi:

```rust
impl Money {
    pub fn add(&self, other: &Money) -> Result<Money, DukuError>;
    pub fn sub(&self, other: &Money) -> Result<Money, DukuError>;
    pub fn mul_quantity(&self, quantity: i64) -> Result<Money, DukuError>;
    pub fn mul_bps(&self, basis_points: i64, rounding: Rounding) -> Result<Money, DukuError>;
    pub fn tax(&self, rate: TaxRate, mode: TaxMode, rounding: Rounding) -> Result<Money, DukuError>;
    pub fn allocate(&self, weights: &[i64]) -> Result<Vec<Money>, DukuError>;
    pub fn format(&self) -> String;
}
```

Invarian:

- `allocate` selalu berjumlah tepat sama dengan `self`.
- Diskon per baris tidak pernah melebihi subtotal baris.
- `sub` tidak pernah menghasilkan saldo negatif untuk total order.
- Overflow diperiksa, bukan dibungkus.

Test:

- Property test: jumlah alokasi selalu sama.
- Property test: pajak inklusif + net = total.
- Kasus mata uang 0, 2, dan 3 desimal.
- Kasus pembulatan tepat di 0,5.

### 7.2 `sawomatang-laravel` — satuan

Tidak punya tabel.

Tipe:

- `Dimension` — `Mass`, `Volume`, `Count`, `Time`, `Length`
- `UnitCode` — string, mis. `g`, `kg`, `ml`, `l`, `pcs`
- `Unit { code, dimension, factor }`
- `Factor { numerator, denominator }`
- `Quantity { amount, unit }`
- `UnitRegistry`

Operasi:

```rust
impl Quantity {
    pub fn convert_to(&self, unit: &Unit, rounding: Rounding) -> Result<Quantity, SawoError>;
    pub fn add(&self, other: &Quantity) -> Result<Quantity, SawoError>;
    pub fn sub(&self, other: &Quantity) -> Result<Quantity, SawoError>;
    pub fn scale(&self, factor: Factor, rounding: Rounding) -> Result<Quantity, SawoError>;
    pub fn to_base(&self, registry: &UnitRegistry) -> Result<i64, SawoError>;
}
```

Invarian:

- Faktor selalu positif.
- Konversi hanya dalam dimensi yang sama.
- `kg` ke `g` tepat 1000, bukan 999.999.
- Pembulatan terjadi sekali di akhir, bukan di setiap langkah.

Test:

- Round-trip convert.
- Konversi resep dari kg ke g.
- Penolakan dimensi campur.

### 7.3 `salakbali-laravel` — kontak

Tabel: `salakbali_contacts`.

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `kind` | string | `customer`, `supplier`, `staff` |
| `display_name` | string | wajib |
| `email` | string nullable | unik jika diisi |
| `phone` | string nullable | |
| `tax_id` | string nullable | |
| `address` | text nullable | |
| `external_ref` | string nullable | integrasi luar |
| `active` | boolean | default true |
| `created_at`, `updated_at` | timestamp | |

Service:

```rust
pub struct Contacts;

impl Contacts {
    pub async fn create(&self, input: NewContact) -> Result<Contact, SalakError>;
    pub async fn update(&self, id: i64, input: UpdateContact) -> Result<Contact, SalakError>;
    pub async fn find(&self, id: i64) -> Result<Option<Contact>, SalakError>;
    pub async fn by_kind(&self, kind: ContactKind, query: ContactQuery) -> Result<Vec<Contact>, SalakError>;
    pub async fn deactivate(&self, id: i64) -> Result<(), SalakError>;
}
```

Aturan:

- `email` unik per kind, bukan global, karena supplier dan customer bisa berbagi email.
- Menghapus kontak tidak dianjurkan; gunakan `active = false`.
- Tidak ada tabel staf terpisah; staf adalah kontak dengan `kind = staff`.

### 7.4 `nanasmadu-laravel` — item master, katalog, harga

Tabel:

- `nanasmadu_items`
- `nanasmadu_products`
- `nanasmadu_variants`
- `nanasmadu_modifier_groups`
- `nanasmadu_modifiers`
- `nanasmadu_prices`

#### `nanasmadu_items`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik, stabil, dipakai di ledger |
| `name` | string | |
| `kind` | string | `ingredient`, `product` |
| `base_unit` | string | kode satuan `sawomatang` |
| `ledger_key` | string nullable | wajib untuk ingredient dan stocked product |
| `active` | boolean | |
| `created_at`, `updated_at` | timestamp | |

#### `nanasmadu_products`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `item_id` | integer | unik, referensi `nanasmadu_items` |
| `category` | string | |
| `description` | text nullable | |
| `stock_mode` | string | `prepared`, `stocked`, `service` |
| `taxable` | boolean | |
| `service_chargeable` | boolean | |
| `active` | boolean | |
| `created_at`, `updated_at` | timestamp | |

#### `nanasmadu_variants`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `product_id` | integer | referensi `nanasmadu_products` |
| `key` | string | unik per produk |
| `name` | string | mis. `Large`, `Hot` |
| `sort` | integer | |
| `active` | boolean | |

#### `nanasmadu_modifier_groups`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `name` | string | mis. `Milk`, `Extra Shot` |
| `min_select` | integer | default 0 |
| `max_select` | integer | default 1 |
| `required` | boolean | |
| `active` | boolean | |

#### `nanasmadu_modifiers`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `group_id` | integer | referensi `nanasmadu_modifier_groups` |
| `key` | string | unik per group |
| `name` | string | |
| `price_delta` | integer | minor unit |
| `currency` | string | |
| `active` | boolean | |

#### `nanasmadu_prices`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `product_id` | integer | referensi `nanasmadu_products` |
| `variant_id` | integer nullable | null = semua varian |
| `outlet_key` | string nullable | null = semua outlet |
| `channel` | string | `dine_in`, `takeaway`, `delivery` |
| `amount` | integer | minor unit |
| `currency` | string | |
| `starts_at` | timestamp nullable | |
| `ends_at` | timestamp nullable | |
| `created_at`, `updated_at` | timestamp | |

Index: `(product_id, variant_id, outlet_key, channel, starts_at)`.

Service:

```rust
pub struct Catalog;

impl Catalog {
    pub async fn create_item(&self, input: NewItem) -> Result<Item, NanasError>;
    pub async fn create_product(&self, input: NewProduct) -> Result<Product, NanasError>;
    pub async fn add_variant(&self, product_id: i64, input: NewVariant) -> Result<Variant, NanasError>;
    pub async fn set_price(&self, input: NewPrice) -> Result<Price, NanasError>;
    pub async fn resolve_price(
        &self,
        product_id: i64,
        variant_id: Option<i64>,
        outlet_key: &str,
        channel: Channel,
        at: Timestamp,
    ) -> Result<Money, NanasError>;
    pub async fn menu(&self, outlet_key: &str, at: Timestamp) -> Result<Vec<MenuEntry>, NanasError>;
}
```

Aturan harga:

1. Cari kombinasi paling spesifik: varian + outlet + channel.
2. Lalu produk + outlet + channel.
3. Lalu produk + null outlet + channel.
4. Jika tidak ada, error `PriceNotFound`.
5. Hanya baris dengan `starts_at <= at < ends_at` yang dihitung.
6. Mata uang harga harus sama dengan mata uang outlet.

Aturan item:

- `key` tidak boleh berubah setelah ada movement.
- `ledger_key` tidak boleh berubah setelah ada movement.
- `stock_mode = prepared` tidak boleh punya `ledger_key`.
- `stock_mode = stocked` wajib punya `ledger_key`.
- `stock_mode = service` tidak boleh punya `ledger_key`.

### 7.5 `pisangambon-laravel` — resep

Tabel:

- `pisangambon_recipes`
- `pisangambon_recipe_lines`
- `pisangambon_modifier_effects`

#### `pisangambon_recipes`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `name` | string | |
| `product_item_id` | integer | item produk |
| `variant_id` | integer nullable | resep khusus varian |
| `version` | integer | naik saat ada perubahan |
| `output_item_id` | integer | item yang dihasilkan |
| `output_quantity` | integer | dalam `output_unit` |
| `output_unit` | string | kode satuan |
| `yield_bps` | integer | 10000 = 100% |
| `active` | boolean | |
| `effective_from` | timestamp | |
| `effective_to` | timestamp nullable | |
| `created_at`, `updated_at` | timestamp | |

#### `pisangambon_recipe_lines`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `recipe_id` | integer | referensi `pisangambon_recipes` |
| `item_id` | integer | bahan |
| `quantity` | integer | dalam `unit` |
| `unit` | string | kode satuan |
| `waste_bps` | integer | default 0 |
| `stage` | string | `prep`, `final` |
| `optional` | boolean | default false |

#### `pisangambon_modifier_effects`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `recipe_id` | integer | referensi `pisangambon_recipes` |
| `modifier_id` | integer | referensi `nanasmadu_modifiers` |
| `item_id` | integer | bahan yang berubah |
| `quantity_delta` | integer | boleh negatif |
| `unit` | string | kode satuan |

Service:

```rust
pub struct Recipes;

impl Recipes {
    pub async fn create_version(&self, input: NewRecipe) -> Result<Recipe, PisangError>;
    pub async fn activate(&self, recipe_id: i64) -> Result<Recipe, PisangError>;
    pub async fn resolve(
        &self,
        product_item_id: i64,
        variant_id: Option<i64>,
        at: Timestamp,
    ) -> Result<Option<Recipe>, PisangError>;
    pub async fn explode(
        &self,
        recipe_id: i64,
        output_quantity: i64,
        modifier_ids: &[i64],
        expand_subrecipes: bool,
    ) -> Result<Explosion, PisangError>;
}
```

Ledakan resep:

1. Ambil versi resep aktif pada `at`.
2. Hitung faktor: `output_quantity / recipe.output_quantity`.
3. Untuk setiap baris: `quantity * faktor`.
4. Terapkan waste: `quantity * (10000 + waste_bps) / 10000`.
5. Terapkan yield: `quantity * 10000 / yield_bps`.
6. Tambahkan efek modifier.
7. Jika `expand_subrecipes`, ulangi untuk baris yang item-nya punya resep aktif.
8. Gabungkan baris dengan item dan satuan yang sama.
9. Konversi ke satuan dasar.
10. Kembalikan `Explosion { lines, warnings }`.

Aturan:

- Siklus resep ditolak dengan `RecipeCycle`.
- Kedalaman maksimal 8.
- Jumlah akhir tidak boleh negatif.
- `output_quantity` harus positif.
- `yield_bps` harus 1–10000.
- `waste_bps` harus 0–10000.

Contoh:

```text
Resep Latte (output 1 pcs):
  espresso  30 ml
  milk      150 ml  waste 5%
  cup        1 pcs

Pesan 2 Latte + extra shot:
  espresso  60 ml + 30 ml (modifier)
  milk      315 ml  (150 * 2 * 1.05)
  cup        2 pcs
```

### 7.6 `manggagedong-laravel` — dapur dan prep

Tabel:

- `manggagedong_batches`
- `manggagedong_batch_movements`
- `manggagedong_fulfillments`
- `manggagedong_fulfillment_lines`
- `manggagedong_waste`

#### `manggagedong_batches`

Batch adalah produksi terencana, mis. menyeduh 5 liter cold brew.

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `recipe_id` | integer | versi resep yang dipakai |
| `output_item_id` | integer | |
| `output_quantity` | integer | satuan dasar |
| `outlet_key` | string | |
| `status` | string | `planned`, `in_progress`, `completed`, `cancelled` |
| `started_at` | timestamp nullable | |
| `completed_at` | timestamp nullable | |
| `reference` | string nullable | |
| `created_at`, `updated_at` | timestamp | |

#### `manggagedong_batch_movements`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `batch_id` | integer | referensi batch |
| `item_id` | integer | |
| `quantity` | integer | satuan dasar, bertanda |
| `kind` | string | `prep_in`, `prep_out` |
| `movement_id` | integer nullable | ID movement `jambubiji` |
| `created_at` | timestamp | |

#### `manggagedong_fulfillments`

Fulfillment adalah konsumsi resep untuk satu baris order, tanpa membuat batch.

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `recipe_id` | integer | versi resep yang dipakai |
| `order_key` | string | referensi order |
| `order_line_id` | integer | referensi baris order |
| `outlet_key` | string | |
| `quantity` | integer | jumlah porsi |
| `status` | string | `done`, `reversed` |
| `created_at`, `updated_at` | timestamp | |

#### `manggagedong_fulfillment_lines`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `fulfillment_id` | integer | referensi fulfillment |
| `item_id` | integer | bahan |
| `quantity` | integer | satuan dasar |
| `movement_id` | integer nullable | ID movement `jambubiji` |
| `created_at` | timestamp | |

#### `manggagedong_waste`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `item_id` | integer | |
| `quantity` | integer | satuan dasar |
| `outlet_key` | string | |
| `reason` | string | `expired`, `damaged`, `spillage`, `test` |
| `reference` | string nullable | |
| `movement_id` | integer nullable | ID movement `jambubiji` |
| `created_at` | timestamp | |

Service:

```rust
pub struct Kitchen;

impl Kitchen {
    pub async fn plan(&self, input: NewBatch) -> Result<PrepBatch, ManggaError>;
    pub async fn start(&self, batch_id: i64) -> Result<PrepBatch, ManggaError>;
    pub async fn complete(&self, batch_id: i64, idempotency_key: &str) -> Result<BatchResult, ManggaError>;
    pub async fn fulfill(&self, input: FulfillOrderLine) -> Result<Fulfillment, ManggaError>;
    pub async fn reverse_fulfillment(&self, fulfillment_id: i64) -> Result<(), ManggaError>;
    pub async fn record_waste(&self, input: NewWaste) -> Result<Waste, ManggaError>;
}
```

Aturan:

- `complete` memakai satu transaksi luar.
- Konsumsi bahan memakai `jambubiji.apply` negatif dengan kind `prep_out`.
- Output batch memakai `jambubiji.apply` positif dengan kind `prep_in`.
- `fulfill` mengonsumsi bahan dengan kind `sale`.
- `reverse_fulfillment` mengembalikan bahan dengan kind `refund` dan menandai
  fulfillment `reversed`. Ini dipakai saat refund.
- `record_waste` memakai kind `waste`.
- Semua movement menyimpan `movement_id` agar bisa diaudit.
- Tidak ada saldo stok di tabel `manggagedong_*`.

### 7.7 `jeruknipis-laravel` — outlet, register, shift

Tabel:

- `jeruknipis_outlets`
- `jeruknipis_registers`
- `jeruknipis_shifts`
- `jeruknipis_cash_counts`
- `jeruknipis_cash_movements`

#### `jeruknipis_outlets`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `name` | string | |
| `timezone` | string | IANA |
| `currency` | string | |
| `tax_rate_bps` | integer | default outlet |
| `service_charge_bps` | integer | default outlet |
| `active` | boolean | |
| `created_at`, `updated_at` | timestamp | |

#### `jeruknipis_registers`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `outlet_id` | integer | referensi outlet |
| `key` | string | unik per outlet |
| `name` | string | |
| `active` | boolean | |

#### `jeruknipis_shifts`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `outlet_id` | integer | |
| `register_id` | integer | |
| `staff_contact_id` | integer | kontak staf |
| `status` | string | `open`, `closed` |
| `opened_at` | timestamp | |
| `closed_at` | timestamp nullable | |
| `opening_float` | integer | minor unit |
| `expected_cash` | integer | minor unit |
| `counted_cash` | integer nullable | minor unit |
| `difference` | integer nullable | minor unit |
| `created_at`, `updated_at` | timestamp | |

#### `jeruknipis_cash_counts`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `shift_id` | integer | |
| `kind` | string | `opening`, `closing`, `spot` |
| `denomination` | integer | minor unit |
| `count` | integer | |
| `created_at` | timestamp | |

#### `jeruknipis_cash_movements`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `shift_id` | integer | |
| `kind` | string | `sale`, `refund`, `payout`, `drop`, `float` |
| `amount` | integer | minor unit, bertanda |
| `reference` | string nullable | |
| `created_at` | timestamp | |

Service:

```rust
pub struct Outlets;

impl Outlets {
    pub async fn create(&self, input: NewOutlet) -> Result<Outlet, JerukError>;
    pub async fn open_register(&self, outlet_id: i64, input: NewRegister) -> Result<Register, JerukError>;
    pub async fn open_shift(&self, input: OpenShift) -> Result<Shift, JerukError>;
    pub async fn record_cash(&self, shift_id: i64, input: CashMovement) -> Result<(), JerukError>;
    pub async fn close_shift(&self, shift_id: i64, counted_cash: i64) -> Result<ShiftSummary, JerukError>;
}
```

Aturan:

- Hanya satu shift `open` per register. Dicek dengan row lock pada register.
- `expected_cash = opening_float + sum(cash_movements)`.
- `difference = counted_cash - expected_cash`.
- Shift tidak bisa ditutup jika masih ada order yang belum `paid`, `fulfilled`, atau
  `void`. Pengecekan ini dilakukan `lecibangkok` sebelum memanggil `close_shift`, karena
  `jeruknipis` tidak boleh bergantung pada `lecibangkok`.
- `lecibangkok` mencatat `sale` dan `refund` tunai ke `jeruk.record_cash` dalam transaksi
  yang sama.

### 7.8 `sirsakratu-laravel` — pembelian

Tabel:

- `sirsakratu_purchase_orders`
- `sirsakratu_po_lines`
- `sirsakratu_receipts`
- `sirsakratu_receipt_lines`
- `sirsakratu_bills`
- `sirsakratu_bill_payments`

#### `sirsakratu_purchase_orders`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `supplier_contact_id` | integer | kontak supplier |
| `outlet_key` | string | tujuan |
| `status` | string | `draft`, `ordered`, `partial`, `received`, `cancelled` |
| `currency` | string | |
| `ordered_at` | timestamp nullable | |
| `expected_at` | timestamp nullable | |
| `notes` | text nullable | |
| `created_at`, `updated_at` | timestamp | |

#### `sirsakratu_po_lines`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `po_id` | integer | |
| `item_id` | integer | item `nanasmadu` |
| `quantity` | integer | dalam `unit` |
| `unit` | string | |
| `unit_price` | integer | minor unit |
| `line_total` | integer | minor unit |
| `received_quantity` | integer | satuan dasar |
| `created_at`, `updated_at` | timestamp | |

#### `sirsakratu_receipts`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `po_id` | integer | |
| `outlet_key` | string | |
| `received_at` | timestamp | |
| `status` | string | `draft`, `posted` |
| `notes` | text nullable | |
| `created_at`, `updated_at` | timestamp | |

#### `sirsakratu_receipt_lines`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `receipt_id` | integer | |
| `po_line_id` | integer | |
| `item_id` | integer | |
| `quantity` | integer | dalam `unit` |
| `unit` | string | |
| `accepted_quantity` | integer | satuan dasar |
| `rejected_quantity` | integer | satuan dasar |
| `unit_cost` | integer | minor unit per satuan dasar |
| `movement_id` | integer nullable | ID movement `jambubiji` |
| `created_at` | timestamp | |

#### `sirsakratu_bills`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik |
| `supplier_contact_id` | integer | |
| `po_id` | integer nullable | |
| `amount` | integer | minor unit |
| `currency` | string | |
| `due_at` | timestamp | |
| `status` | string | `open`, `partial`, `paid`, `void` |
| `created_at`, `updated_at` | timestamp | |

#### `sirsakratu_bill_payments`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `bill_id` | integer | |
| `amount` | integer | minor unit |
| `paid_at` | timestamp | |
| `reference` | string nullable | |

Service:

```rust
pub struct Procurement;

impl Procurement {
    pub async fn create_po(&self, input: NewPurchaseOrder) -> Result<PurchaseOrder, SirsakError>;
    pub async fn order(&self, po_id: i64) -> Result<PurchaseOrder, SirsakError>;
    pub async fn receive(&self, input: NewReceipt) -> Result<ReceiptResult, SirsakError>;
    pub async fn create_bill(&self, input: NewBill) -> Result<Bill, SirsakError>;
    pub async fn pay_bill(&self, bill_id: i64, amount: i64, reference: Option<&str>) -> Result<Bill, SirsakError>;
}
```

Aturan penerimaan:

1. Hanya PO `ordered` atau `partial` yang bisa diterima.
2. `accepted_quantity + rejected_quantity <= sisa quantity PO line`.
3. `accepted_quantity` menulis `jambubiji.apply` positif:
   - item: `nanasmadu_items.ledger_key`
   - location: `store:<outlet_key>` atau `outlet:<key>`
   - kind: `receive`
   - reference: `po:<key>`
   - idempotency: `sirsakratu:receipt:<receipt_key>:line:<receipt_line_id>`
4. `rejected_quantity` tidak menulis movement. Barang ditolak tidak pernah masuk stok.
5. Status PO menjadi `partial` atau `received` berdasarkan total diterima.
6. `unit_cost` disimpan di receipt line. COGS dihitung dari sini, bukan dari harga jual.

### 7.9 `markisaungu-laravel` — loyalitas

Tabel:

- `markisaungu_tiers`
- `markisaungu_members`
- `markisaungu_point_entries`

#### `markisaungu_tiers`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `name` | string | |
| `threshold_points` | integer | |
| `earn_bps` | integer | default 100 |
| `benefits` | json | |
| `active` | boolean | |

#### `markisaungu_members`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `contact_id` | integer | unik |
| `code` | string | unik |
| `tier_id` | integer nullable | |
| `points_balance` | integer | cache, dihitung ulang dari entries |
| `joined_at` | timestamp | |
| `active` | boolean | |
| `created_at`, `updated_at` | timestamp | |

#### `markisaungu_point_entries`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `member_id` | integer | |
| `delta` | integer | positif earn, negatif redeem/expire |
| `kind` | string | `earn`, `redeem`, `expire`, `adjust` |
| `reason` | string | |
| `reference` | string nullable | |
| `order_key` | string nullable | |
| `expires_at` | timestamp nullable | |
| `idempotency_key` | string nullable | unik |
| `created_at` | timestamp | |

Service:

```rust
pub struct Loyalty;

impl Loyalty {
    pub async fn enroll(&self, contact_id: i64, code: &str) -> Result<Member, MarkisaError>;
    pub async fn earn(&self, input: EarnPoints) -> Result<PointEntry, MarkisaError>;
    pub async fn redeem(&self, input: RedeemPoints) -> Result<PointEntry, MarkisaError>;
    pub async fn balance(&self, member_id: i64) -> Result<i64, MarkisaError>;
    pub async fn evaluate_tier(&self, member_id: i64) -> Result<Tier, MarkisaError>;
    pub async fn expire(&self, at: Timestamp) -> Result<usize, MarkisaError>;
}
```

Aturan:

- Poin adalah integer, bukan uang.
- `earn` dan `redeem` menerima idempotency key.
- `redeem` menolak jika saldo kurang.
- `points_balance` adalah cache; sumber kebenaran adalah jumlah `point_entries`.
- `expire` dijalankan schedule harian, menulis entry `expire`.
- Tier dihitung dari total poin earn seumur hidup, bukan saldo.
- `markisaungu` tidak tahu order; `lecibangkok` yang memanggil.

### 7.10 `lecibangkok-laravel` — order dan kasir

Tabel:

- `lecibangkok_orders`
- `lecibangkok_order_lines`
- `lecibangkok_line_modifiers`
- `lecibangkok_payments`
- `lecibangkok_refunds`
- `lecibangkok_order_discounts`
- `lecibangkok_order_events`

#### `lecibangkok_orders`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `key` | string | unik, ULID |
| `outlet_id` | integer | |
| `register_id` | integer | |
| `shift_id` | integer | |
| `customer_contact_id` | integer nullable | |
| `member_id` | integer nullable | |
| `status` | string | lihat state machine |
| `channel` | string | `dine_in`, `takeaway`, `delivery` |
| `currency` | string | |
| `subtotal` | integer | minor unit |
| `discount_total` | integer | minor unit |
| `service_total` | integer | minor unit |
| `tax_total` | integer | minor unit |
| `rounding_total` | integer | minor unit |
| `grand_total` | integer | minor unit |
| `paid_total` | integer | minor unit |
| `change_total` | integer | minor unit |
| `points_earned` | integer | |
| `points_redeemed` | integer | |
| `notes` | text nullable | |
| `opened_at` | timestamp | |
| `confirmed_at` | timestamp nullable | |
| `paid_at` | timestamp nullable | |
| `fulfilled_at` | timestamp nullable | |
| `voided_at` | timestamp nullable | |
| `created_at`, `updated_at` | timestamp | |

#### `lecibangkok_order_lines`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `order_id` | integer | |
| `product_item_id` | integer | |
| `variant_id` | integer nullable | |
| `recipe_id` | integer nullable | versi yang dipakai |
| `quantity` | integer | |
| `unit_price` | integer | minor unit |
| `line_subtotal` | integer | minor unit |
| `line_discount` | integer | minor unit |
| `line_service` | integer | minor unit |
| `line_tax` | integer | minor unit |
| `line_total` | integer | minor unit |
| `status` | string | `active`, `void`, `refunded` |
| `notes` | text nullable | |

#### `lecibangkok_line_modifiers`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `line_id` | integer | |
| `modifier_id` | integer | |
| `quantity` | integer | default 1 |
| `price_delta` | integer | minor unit |

#### `lecibangkok_payments`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `order_id` | integer | |
| `method` | string | `cash`, `card`, `qris`, `transfer`, `other` |
| `amount` | integer | minor unit |
| `currency` | string | |
| `reference` | string nullable | |
| `status` | string | `captured`, `void`, `refunded` |
| `paid_at` | timestamp | |
| `idempotency_key` | string nullable | unik |

#### `lecibangkok_refunds`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `order_id` | integer | |
| `payment_id` | integer nullable | |
| `amount` | integer | minor unit |
| `reason` | string | |
| `status` | string | `pending`, `done`, `void` |
| `refunded_at` | timestamp nullable | |
| `idempotency_key` | string nullable | unik |

#### `lecibangkok_order_discounts`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `order_id` | integer | |
| `coupon_id` | integer nullable | |
| `code` | string nullable | |
| `amount` | integer | minor unit |
| `currency` | string | |
| `redemption_id` | integer nullable | |
| `revoked_at` | timestamp nullable | |
| `created_at` | timestamp | |

#### `lecibangkok_order_events`

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| `id` | integer | primary key |
| `order_id` | integer | |
| `kind` | string | `opened`, `confirmed`, `paid`, `fulfilled`, `void`, `refunded` |
| `payload` | json nullable | |
| `created_at` | timestamp | |

Service:

```rust
pub struct Cashier;

impl Cashier {
    pub async fn open(&self, input: NewOrder) -> Result<Order, LeciError>;
    pub async fn add_line(&self, order_id: i64, input: AddLine) -> Result<OrderLine, LeciError>;
    pub async fn apply_coupon(&self, order_id: i64, code: &str, redeemer: Option<Redeemer>) -> Result<AppliedDiscount, LeciError>;
    pub async fn confirm(&self, order_id: i64, idempotency_key: &str) -> Result<Order, LeciError>;
    pub async fn pay(&self, order_id: i64, input: Payment) -> Result<Payment, LeciError>;
    pub async fn fulfill(&self, order_id: i64, idempotency_key: &str) -> Result<FulfillmentResult, LeciError>;
    pub async fn void(&self, order_id: i64, reason: &str) -> Result<Order, LeciError>;
    pub async fn refund(&self, order_id: i64, input: Refund) -> Result<Refund, LeciError>;
    pub async fn totals(&self, order_id: i64) -> Result<OrderTotals, LeciError>;
}
```

`Cashier` adalah pemilik domain order. `pay`, `fulfill`, dan `refund` mengubah state order,
jadi ketiganya tetap di sini. `matchalatte` memanggil `Cashier` dan tidak menyalin
logikanya (bagian 3.1.1).

State machine:

```text
draft ──confirm──> confirmed ──pay lunas──> paid ──fulfill──> fulfilled
  │                   │                      │                  │
  └──────void─────────┴──────────void────────┴──────void────────┘
                                      │
                                      └──refund──> partially_refunded / refunded
```

Aturan transisi:

- `draft` hanya boleh menambah baris, diskon, dan confirm.
- `confirmed` hanya boleh membayar, void, atau menambah pembayaran.
- `paid` hanya boleh fulfill, void (dengan alasan), atau refund.
- `fulfilled` hanya boleh refund.
- `void` dan `refunded` final.
- Setiap transisi menulis `lecibangkok_order_events`.

Perhitungan total:

1. `subtotal = sum(line_subtotal)`.
2. Diskon order dialokasikan ke baris lewat `dukupalembang::allocate`.
3. `line_service = (line_subtotal - line_discount) * service_bps`.
4. `line_tax` dihitung sesuai `TaxMode` produk.
5. `grand_total = subtotal - discount + service + tax + rounding`.
6. `paid_total = sum(payment captured)`.
7. `change_total = max(0, paid_total - grand_total)`.

Reservasi stok:

- Default: tidak ada claim saat `confirm`; stok dikonsumsi saat `fulfill`.
- Mode aman: `confirm` membuat claim `[now, now + hold_duration)` dengan owner
  `order:<key>` untuk setiap item yang dibutuhkan. `fulfill` memakai `consume`.
  `void` memakai `release`.
- Mode dipilih lewat config `reservation_mode`: `none` atau `claim`.
- Untuk kafe dengan waktu penyajian pendek, default `none`.
- Untuk order online atau pre-order, `claim` dianjurkan.

Fulfillment:

- Untuk setiap baris:
  - `stock_mode = prepared`: panggil `mangga.fulfill` dengan `recipe_id` yang sudah
    dipin di baris.
  - `stock_mode = stocked`: panggil `jambubiji.apply` negatif dengan kind `sale`.
  - `stock_mode = service`: tidak ada movement.
- `fulfill` harus idempotent. Jika dipanggil ulang, kembalikan hasil yang sama.
- Jika stok kurang, seluruh transaksi rollback dan order tetap `paid`.

Void:

- Hanya sebelum `fulfilled`.
- Release claim jika ada.
- Revoke diskon jika sudah redeem.
- Tidak ada movement stok karena stok belum dikonsumsi.
- Tulis event `void`.

Refund:

- Refund penuh atau per baris.
- `mangga.reverse_fulfillment` untuk baris prepared.
- `jambubiji.apply` positif untuk baris stocked.
- `nanasmuda.revoke` untuk diskon.
- `markisaungu` reverse poin earn dan kembalikan poin redeem.
- Refund tunai mencatat `jeruk.record_cash` negatif.
- Status order menjadi `partially_refunded` atau `refunded`.

### 7.11 `matchalatte-laravel` — komposisi dan kontrak publik

Batas (bagian 3.1.1): `matchalatte` memiliki kontrak publik, tugas lintas domain, dan domain
operasional sendiri. Ia memiliki tabel untuk state operasional yang tidak dimiliki package
bawah, tetapi tidak menyalin tugas atau state milik package bawah.

Isi:

- `MatchalatteServiceProvider` untuk config, migrasi terpusat, dan service `Cafe`.
- `pub fn register(providers: &mut laravel::foundation::Providers)` yang mendaftarkan
  semua provider package dengan urutan aman.
- `src/structs/`: DTO input, DTO output, ID, enum, error, event, dan read model milik
  `matchalatte` sendiri.
- `src/engine/`: tugas lintas domain (onboarding, tutup hari, laporan, rekonsiliasi,
  stocktake), komposisi tugas pemilik, dan domain operasional `matchalatte`.

**DILARANG** memakai `pub use <dependency>::*`, menaruh tipe dependency di field,
parameter, atau return type publik, atau membungkus error dependency sebagai varian
`CafeError`. Peta input dan error dilakukan di batas `matchalatte`.

Bentuk API: `Cafe` dengan sub-service per area, bukan satu struct raksasa.

```rust
pub struct Cafe;

impl Cafe {
    pub fn orders(&self) -> Orders;
    pub fn catalog(&self) -> Catalog;
    pub fn kitchen(&self) -> Kitchen;
    pub fn procurement(&self) -> Procurement;
    pub fn outlets(&self) -> Outlets;
    pub fn loyalty(&self) -> Loyalty;
    pub fn operations(&self) -> Operations;
    pub fn reports(&self) -> Reports;
}
```

`Orders` adalah permukaan tipis milik `matchalatte` di atas `lecibangkok::Cashier`:
DTO-nya milik `matchalatte`, sedangkan state machine, `pay`, `fulfill`, dan `refund`
tetap dieksekusi `Cashier`. Redemption kupon melalui `apply_coupon` memakai redeemer
turunan order — member bila terdaftar, else kontak customer, else order itu sendiri —
sehingga limit per-user `nanasmuda` menghitung per member/customer lintas order.

```rust
impl Orders {
    pub async fn open(&self, input: NewOrder) -> CafeResult<OrderView>;
    pub async fn add_line(&self, order_id: OrderId, input: NewLine) -> CafeResult<LineView>;
    pub async fn apply_coupon(&self, order_id: OrderId, code: &str) -> CafeResult<DiscountView>;
    pub async fn confirm(&self, order_id: OrderId, key: &str) -> CafeResult<OrderView>;
    pub async fn pay(&self, order_id: OrderId, payment: NewPayment) -> CafeResult<PaymentView>;
    pub async fn fulfill(&self, order_id: OrderId, key: &str) -> CafeResult<FulfillmentView>;
    pub async fn refund(&self, order_id: OrderId, input: NewRefund) -> CafeResult<RefundView>;
    pub async fn totals(&self, order_id: OrderId) -> CafeResult<TotalsView>;
    pub async fn get(&self, order_id: OrderId) -> CafeResult<OrderView>;
    pub async fn find(&self, order_id: OrderId) -> CafeResult<Option<OrderView>>;
    pub async fn for_shift(&self, shift_id: ShiftId) -> CafeResult<Vec<OrderView>>;
}

impl Cafe {
    pub async fn sell(&self, input: SaleInput) -> CafeResult<SaleResult>;
}
```

`for_shift` adalah read model lintas domain: `matchalatte` memanggil
`Cashier::orders_for_shift`, query milik pemilik state order, lalu memetakan hasilnya ke
`OrderView`. `lecibangkok` tidak mengenal `matchalatte`.

`Operations` memegang tugas yang tidak punya pemilik tunggal di package bawah:

```rust
impl Operations {
    pub async fn close_day(&self, input: NewDayClose) -> CafeResult<DayCloseView>;
    pub async fn open_stocktake(&self, input: NewStocktake) -> CafeResult<StocktakeView>;
    pub async fn close_stocktake(&self, stocktake_id: i64, key: &str) -> CafeResult<StocktakeView>;
    pub async fn reconcile(&self, input: NewReconciliation) -> CafeResult<ReconciliationView>;
    pub async fn onboard_outlet(&self, input: NewOnboarding) -> CafeResult<OnboardingView>;
}

impl Reports {
    pub async fn sales_summary(&self, orders: &[OrderId]) -> CafeResult<SalesSummaryView>;
    pub async fn snapshot(&self, input: NewReportSnapshot) -> CafeResult<ReportSnapshotView>;
}
```

Perilaku yang mengikat implementasi:

- `close_day` membaca order per shift lewat `Orders::for_shift`, menjumlahkan grand total,
  pembayaran, dan refund, lalu menyimpan satu baris `matchalatte_day_closes`. Kas yang
  diharapkan hanya menghitung pembayaran tunai dan refund yang menunjuk pembayaran tunai.
  Idempoten per key; outlet dan tanggal yang sama dengan key lain ditolak.
- `open_stocktake` membaca kuantitas yang diharapkan dari `jambubiji` lewat service ledger,
  bukan dari tabel salinan. `close_stocktake` mengirim setiap selisih lewat
  `Ledger::apply` dengan idempotency key, lalu menutup sesi. Close yang diulang tidak
  memposting selisih dua kali.
- `reconcile` menulis run dan temuannya dalam satu transaksi, lalu tidak menghitung ulang.
  Key yang sama mengembalikan run tersimpan tanpa membaca owner lagi. Temuan yang
  dilaporkan: `payment_mismatch`, `missing_item`, dan `missing_ledger_account`.
- `Reports::snapshot` menulis satu baris immutable per key; key yang sama mengembalikan
  snapshot pertama.
- `onboard_outlet` membuat outlet dan register pertama lewat service pemilik, lalu mencatat
  run. Satu run per outlet; key yang sama mengembalikan run yang sudah ada.
- Daftar `shift_ids` pada `close_day`, `reconcile`, dan `Reports::snapshot` dibaca satu
  kali per run: ID shift yang berulang tidak menghitung order atau temuan dua kali.

`sell` adalah komposisi: open → line → confirm → pay → fulfill. Setiap langkah memanggil
`Orders`, dan `Orders` memanggil `Cashier`. `Cafe` tidak memiliki transisi order sendiri.

Tugas lintas domain yang menjadi milik `matchalatte`:

| Tugas | Alasan |
| --- | --- |
| `close_day` | shift, penjualan, kas, dan stok berada di empat package |
| `stocktake` | katalog, ledger, dan outlet harus cocok dalam satu transaksi |
| `reconcile` | order, ledger, dan katalog dibandingkan lintas domain; hasilnya disimpan sebagai run |
| `reports` | read model lintas tabel dan lintas domain |
| `onboard_outlet` | outlet, register, katalog awal, dan resep dibuat bersama |

#### Domain operasional milik `matchalatte`

`matchalatte` menyimpan state yang hanya lahir di level lintas domain. Tabel ini tidak
menduplikasi state package bawah; isinya status, periode, dan hasil agregasi.

| Konsep | Tabel | State dan invariant |
| --- | --- | --- |
| Tutup hari | `matchalatte_day_closes` | Periode, outlet, waktu tutup, total snapshot, status. Satu close per periode dan outlet; idempoten. |
| Stocktake | `matchalatte_stocktakes`, `matchalatte_stocktake_lines` | Sesi, status, hitungan per item, selisih. Satu sesi aktif per outlet; penyesuaian dikirim lewat service pemilik stok. |
| Rekonsiliasi | `matchalatte_reconciliations`, `matchalatte_reconciliation_findings` | Periode, sumber, status, dan temuan per run. Satu run idempoten per key; temuan ditulis bersama run dan tidak dihitung ulang. |
| Snapshot laporan | `matchalatte_report_snapshots` | Jenis laporan, periode, payload agregat, waktu dibuat. Immutable setelah ditulis. |
| Onboarding | `matchalatte_onboarding_runs` | Langkah, status, hasil. Satu run aktif per outlet. |

Aturan:

- Semua tabel berprefix `matchalatte_`.
- Referensi ke outlet, shift, item, atau ledger memakai ID opaque berindeks, tanpa FK lintas
  package.
- Menulis state package bawah tetap lewat service pemiliknya, bukan `INSERT`/`UPDATE` langsung.
- Snapshot laporan boleh menyimpan agregat, tetapi bukan salinan record domain.
- Migrasi `matchalatte` ikut didaftarkan provider; urutannya setelah semua provider domain.

- Config:

```rust
#[derive(Clone, Debug, Section)]
pub struct MatchalatteConfig {
    #[env("MATCHALATTE_CURRENCY", default = "IDR")]
    pub currency: String,
    #[env("MATCHALATTE_TAX_RATE_BPS", default = "1100")]
    pub tax_rate_bps: i64,
    #[env("MATCHALATTE_SERVICE_CHARGE_BPS", default = "0")]
    pub service_charge_bps: i64,
    #[env("MATCHALATTE_ROUNDING", default = "half_up")]
    pub rounding: String,
    #[env("MATCHALATTE_RESERVATION_MODE", default = "none")]
    pub reservation_mode: String,
    #[env("MATCHALATTE_ORDER_HOLD_MINUTES", default = "15")]
    pub order_hold_minutes: i64,
}
```

Urutan registrasi provider:

```text
JambubijiServiceProvider
NanasmudaServiceProvider
SalakbaliServiceProvider
NanasmaduServiceProvider
PisangambonServiceProvider
JeruknipisServiceProvider
SirsakratuServiceProvider
MarkisaunguServiceProvider
ManggagedongServiceProvider
LecibangkokServiceProvider
MatchalatteServiceProvider
```

Package murni (`dukupalembang`, `sawomatang`) tidak punya provider. Jika nanti butuh config, baru
tambahkan.

---

### C.2 Former PLAN section 13: project layout

## 13. Layout proyek

Setiap package adalah proyek Cargo terpisah di `/root/project/<nama>-laravel-rust`,
berdiri sendiri seperti `jambubiji-laravel-rust` dan `nanasmuda-laravel-rust`.
Tidak ada Cargo workspace gabungan; dependency internal memakai versi registry crates.io pada manifest yang dipublish. Kerja lokal terhadap checkout sibling memakai patch sementara yang tidak dicommit.

```text
/root/project/
├── jambubiji-laravel-rust/          kernel eksternal, repo `jambubiji-laravel-rust`
├── nanasmuda-laravel-rust/       (mesin diskon eksternal)
├── dukupalembang-laravel-rust/
├── sawomatang-laravel-rust/
├── salakbali-laravel-rust/
├── nanasmadu-laravel-rust/
├── pisangambon-laravel-rust/
├── manggagedong-laravel-rust/
├── jeruknipis-laravel-rust/
├── sirsakratu-laravel-rust/
├── markisaungu-laravel-rust/
├── lecibangkok-laravel-rust/
└── matchalatte-laravel-rust/
    ├── PLAN.md                  dokumen ini
    ├── Cargo.toml               crate komposisi + playground
    ├── playground/              aplikasi integrasi semua provider
    └── ...
```

Setiap direktori package memakai layout template `everything-laravel-rust`:

```text
<nama>-laravel-rust/
├── Cargo.toml
├── build.rs
├── rustfmt.toml
├── src/
│   ├── lib.rs
│   ├── provider.rs
│   └── ...
├── database/migrations/
├── tests/
│   ├── common/mod.rs
│   └── <nama>.rs
├── playground/                aplikasi contoh yang memakai package
├── docs/
├── docker/ dan docker-compose.yml
├── .github/workflows/
├── justfile
├── README.md
├── CHANGELOG.md
├── LICENSE.md
└── Cargo.lock
```

Dependency internal di `Cargo.toml`:

```toml
dukupalembang-laravel = "0.1.8"
sawomatang-laravel = "0.1.8"
jambubiji-laravel = "0.1.8"
nanasmuda-laravel = "0.1.8"
```

Catatan: `jambubiji-laravel` dan `nanasmuda-laravel` kini terbit di crates.io
dan dideklarasikan dengan versi registry seperti dependency internal lain.

### 13.1 Wajib: package baru dari `everything-laravel-rust`

Setiap package baru WAJIB diinisialisasi dari template
`https://github.com/sarvamel/everything-laravel-rust`, bukan dari nol.

1. Salin repository template tanpa `.git`, `target`, dan `playground/.env`:

   ```sh
   cp -r everything-laravel-rust <nama>-laravel-rust
   cd <nama>-laravel-rust
   rm -rf .git target playground/.env
   ```

2. Jalankan inisialisasi nama. Script menolak berjalan pada salinan yang sudah diubah:

   ```sh
   scripts/init-package.sh <nama>-laravel
   ```

3. Port ke `laravel-rust` 0.3.0:
   - `Cargo.toml` dan `playground/Cargo.toml`: `laravel-rust = "0.3.0"`.
   - Registrasi migrasi di provider memakai makro level modul:
     `laravel::db::migrations!(fn package_migrations = "database/migrations");`
     lalu `app.migrations().add(package_migrations());`.
   - Migrasi memakai `laravel::db::Transaction`, bukan `AnyTransaction`.
   - `tests/common/mod.rs` memakai makro migrasi level modul yang sama.
4. Hapus fitur contoh: greeting, command `*:greet`, route, view, asset, model
   `ExampleRecord`, dan migrasi `example_records`. Ganti dengan tipe dan tabel package.
5. Sesuaikan `Cargo.toml`: `description`, `repository`
   (`https://github.com/sarvamel/<nama>-laravel-rust`), `keywords`, `include`.
6. Tambahkan dependency internal sesuai DAG di bagian 5.
7. Jalankan gate package:

   ```sh
   cargo test -p <nama>-laravel --all-targets --features sqlite
   cargo test -p <nama>-laravel --doc --features sqlite
   cargo clippy -p <nama>-laravel --all-targets -- -D warnings
   RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p <nama>-laravel --features sqlite
   ```

8. `playground/` wajib tetap ada dan mendaftarkan provider package; ini yang
   membuktikan package bisa dipakai aplikasi Laravel for Rust.

---

### C.3 Former PLAN section 14: testing detail

## 14. Testing

### 14.1 Piramida

| Lapisan | Jenis | Tools |
| --- | --- | --- |
| Pure | unit + property | `cargo test`, `proptest` |
| Package DB | integrasi SQLite | `laravel::test`, `refresh_database` |
| Lintas package | integrasi SQLite | test integrasi dengan semua provider |
| Database nyata | integrasi PostgreSQL/MySQL | CI service container |
| Concurrency | dua transaksi paralel | PostgreSQL |

### 14.2 Test wajib

`dukupalembang`:

- Alokasi diskon selalu berjumlah tepat.
- Pajak inklusif dan eksklusif.
- Mata uang 0, 2, 3 desimal.
- Overflow ditolak.

`sawomatang`:

- Konversi kg ↔ g, l ↔ ml.
- Round-trip.
- Dimensi campur ditolak.

`nanasmadu`:

- Resolusi harga paling spesifik.
- Harga kedaluwarsa tidak dipakai.
- Mata uang salah ditolak.
- Prepared product tidak punya ledger key.

`pisangambon`:

- Scaling batch.
- Yield dan waste.
- Modifier menambah bahan.
- Sub-resep.
- Siklus ditolak.
- Kedalaman maksimal.

`manggagedong`:

- Batch complete menulis movement masuk dan keluar.
- Fulfillment menulis movement sale.
- Reverse fulfillment mengembalikan bahan.
- Idempotency.

`sirsakratu`:

- Penerimaan partial.
- Over-receive ditolak.
- Rejected tidak masuk stok.
- Idempotency per receipt line.

`jeruknipis`:

- Satu shift open per register.
- Expected cash benar.
- Selisih kas.
- Shift dengan order terbuka ditolak (dicek di `lecibangkok`).

`markisaungu`:

- Earn, redeem, expire.
- Saldo tidak negatif.
- Idempotency.
- Tier evaluation.

`lecibangkok`:

- State machine lengkap.
- Split payment.
- Diskon dan alokasi.
- Pajak dan service.
- Void dan refund.
- Reservasi claim.
- Fulfillment prepared dan stocked.
- Loyalty earn/redeem.
- Idempotency.

`matchalatte`:

- Registrasi provider.
- Facade.
- Alur end-to-end: terima barang → resep → jual → refund → tutup shift.
- Komposisi memanggil lookup trait owner tanpa me-re-export trait atau tipe owner.

API integrasi, untuk setiap package owner di bagian 3.7:

- Model consumer di dalam test mengimplementasikan trait `Has*`; lookup mengembalikan record
  yang sama dengan ID bertipe.
- Fragmen migrasi menghasilkan kolom nullable berindeks tanpa foreign key lintas package.
- `by_ids` mengembalikan semua record yang diminta tanpa duplikasi.
- Event terkirim setelah commit.
- Test hanya mengimpor permukaan publik owner; source owner tidak menyebut consumer.

### 14.3 Aturan test

- Setiap bug diperbaiki dengan test regresi.
- Test tidak memakai `sleep`.
- Waktu eksplisit: service menerima `at: Timestamp` bila perilakunya bergantung waktu.
- Test database memakai migrasi asli, bukan schema palsu.
- Test Postgres/MySQL wajib untuk fitur yang memakai row lock atau constraint.

---

### C.4 Former PLAN section 16: roadmap (historical phases)

## 16. Roadmap

### Fase 0 — Kerangka

- Buat 11 repository dari template `everything-laravel-rust`, satu direktori per package.
- Sesuaikan nama, `laravel-rust` 0.3.0, path dependency sesuai DAG, dan playground.
- CI dasar, lints, license, README, `CHANGELOG`.
- Kriteria: setiap package lulus `cargo check` dan `cargo test --features sqlite`,
  playground berjalan, CI hijau.

### Fase 1 — Fondasi

- `dukupalembang`, `sawomatang`, `salakbali`.
- Test unit dan property.
- Dokumentasi tipe dan aturan.
- Kriteria: semua test lulus, clippy bersih.

### Fase 2 — Katalog dan resep

- `nanasmadu`, `pisangambon`.
- Test harga, resep, yield, waste, modifier, sub-resep.
- Kriteria: tidak ada dependency ke `jambubiji`.

### Fase 3 — Stok dan pembelian

- Integrasi `jambubiji`.
- `manggagedong`, `sirsakratu`.
- Test penerimaan, batch, fulfill, waste.
- Test idempotency dan concurrency di PostgreSQL.
- Kriteria: tidak ada saldo stok di luar `jambubiji`.

### Fase 4 — Outlet dan loyalitas

- `jeruknipis`, `markisaungu`.
- Test shift, kas, poin, expiry.
- Kriteria: perhitungan kas dan poin akurat.

### Fase 5 — Order

- `lecibangkok`.
- Test state machine, diskon, pajak, split payment, void, refund.
- Kriteria: alur end-to-end lulus.

### Fase 6 — Komposisi dan kontrak publik

- `matchalatte`.
- Provider, config, `Cafe` dengan sub-service, dan DTO milik sendiri.
- Tugas lintas domain: tutup hari, laporan, rekonsiliasi, stocktake.
- Test kontrak: konsumen hanya mengimpor `matchalatte`; tidak ada tipe/modul/error
  dependency di API publik.
- Kriteria: satu provider mendaftarkan semua; `pay`, `fulfill`, dan `refund` tetap
  dieksekusi `lecibangkok` (bagian 3.1.1).

### Fase 7 — Hardening

- PostgreSQL/MySQL penuh.
- Load test sederhana.
- Review keamanan pada batas package.
- Dokumentasi developer dan operator.
- Publish dry-run.
- Kriteria: semua gate lulus; publish menunggu persetujuan operator.

Catatan: UI, auth, otorisasi, dan aplikasi penuh berada di luar roadmap ini dan
direncanakan di proyek konsumen setelah `matchalatte` stabil.

---

### C.5 Former PLAN section 17: risks and open questions (historical)

## 17. Risiko dan pertanyaan terbuka

### 17.1 Risiko

| Risiko | Dampak | Mitigasi |
| --- | --- | --- |
| Nama opaque menyulitkan onboarding | salah pakai package | dokumentasi peta nama, tipe fungsional, prelude |
| `nanasmuda` belum mengembalikan `redemption_id` | refund tidak bisa revoke | ubah `nanasmuda` 0.1.x |
| `jambubiji` belum dipublish | dependency rilis | path/git sampai publish |
| Transaksi bersarang | rollback tidak terduga | test integrasi, dokumentasi savepoint |
| Deadlock | request gagal | urutan kunci, retry, PostgreSQL test |
| Presisi uang | selisih kas | integer minor unit, alokasi largest remainder |
| Presisi satuan | selisih stok | faktor rasional, pembulatan eksplisit |
| Resep berubah | COGS historis berubah | versi immutable, pin `recipe_id` |
| Scope creep | package membengkak | batas package, DAG gate |
| Nama crate diambil orang | rename mendadak | buat repo GitHub sekarang, publish saat siap |
| Godaan menambah UI lebih awal | backend tertunda | batas cakupan bagian 12, UI di proyek konsumen |
| SQLite berbeda dari produksi | bug lolos | CI PostgreSQL/MySQL wajib |

### 17.2 Pertanyaan terbuka

1. Apakah `nanasmadu` cukup menjadi item master, atau perlu package `bahan` terpisah?
2. Apakah `manggagedong` perlu dipisah dari `pisangambon`, atau digabung sampai fase 3?
3. Apakah COGS butuh package `harga` sendiri, atau cukup dari `sirsakratu_receipt_lines`?
4. Apakah reservasi stok default `none` atau `claim`?
5. Apakah konsumen pertama memakai HTTP JSON, Inertia, atau MiniJinja? (diputuskan di
   proyek konsumen, bukan di repo ini)
6. Apakah perlu multi-outlet sejak fase 1, atau satu outlet dulu?
7. Apakah perlu multi-mata uang, atau satu mata uang per outlet?
8. Apakah perlu integrasi printer thermal, atau browser print dulu? (di proyek konsumen)
9. Apakah perlu offline mode untuk POS? (di proyek konsumen)
10. Kapan waktu publish pertama, mengingat nama crate masih kosong?

---

### C.6 Former PLAN section 19: API examples

## 19. Lampiran: contoh API

### 19.1 Order

```rust
use matchalatte_laravel::{
    Cafe, Channel, ItemId, NewLine, NewOrder, NewPayment, OutletId, PaymentMethod, RegisterId, ShiftId,
};

let cafe = Cafe::new();
let order = cafe
    .orders()
    .open(NewOrder::new(
        OutletId::new(1),
        RegisterId::new(1),
        ShiftId::new(7),
        Channel::DineIn,
        "IDR",
    ))
    .await?;

cafe
    .orders()
    .add_line(
        order.id,
        NewLine::new(ItemId::new(42), 2)
            .variant(matchalatte_laravel::VariantId::new(3))
            .modifier(matchalatte_laravel::ModifierId::new(11)),
    )
    .await?;

cafe.orders().apply_coupon(order.id, "HEMAT10").await?;

cafe.orders().confirm(order.id, "matchalatte:order:1:confirm").await?;

cafe
    .orders()
    .pay(
        order.id,
        NewPayment::new(PaymentMethod::Cash, 50_000, "IDR").key("matchalatte:order:1:pay"),
    )
    .await?;

cafe.orders().fulfill(order.id, "matchalatte:order:1:fulfill").await?;
```

Untuk alur satu panggilan, `Cafe::sell` melakukan open → line → confirm → pay → fulfill.
Key confirm dan fulfill dibentuk dari ID order; pembayaran diteruskan apa adanya
tanpa key idempotensi sendiri, jadi alur manual diperlukan untuk pembayaran yang
aman terhadap retry:

```rust
use matchalatte_laravel::{Cafe, SaleInput, SaleLine};

let new_order = NewOrder::new(
    OutletId::new(1),
    RegisterId::new(1),
    ShiftId::new(7),
    Channel::DineIn,
    "IDR",
);

let result = Cafe::new()
    .sell(SaleInput::new(
        new_order,
        SaleLine::new(ItemId::new(42), 2),
        NewPayment::new(PaymentMethod::Cash, 20_000, "IDR"),
    ))
    .await?;

assert_eq!(result.order.status, matchalatte_laravel::OrderStatus::Fulfilled);
```

### 19.2 Penerimaan

```rust
use matchalatte_laravel::{NewReceipt, NewReceiptLine};

let receipt = cafe
    .procurement()
    .receive(NewReceipt::new(
        "receipt-1",
        purchase_order.id,
        "outlet-a",
        vec![NewReceiptLine::new(po_line.id, 10_000, "g", 9_800, 200, 120)],
    ))
    .await?;
```

### 19.3 Resep dan batch

```rust
use matchalatte_laravel::{BatchStatus, NewBatch};

let batch = cafe
    .kitchen()
    .produce(NewBatch::new("batch-1", recipe_id.into(), 5, "outlet-a"))
    .await?;

assert_eq!(batch.status, BatchStatus::Completed);

for movement in &batch.movements {
    println!("{}: {} ({})", movement.item_id.get(), movement.quantity, movement.consumed);
}
```

`produce` merencanakan dan menyelesaikan batch dalam satu panggilan; `complete` dipakai
bila batch direncanakan lebih dulu. Keduanya menulis gerakan lewat `jambubiji`, bukan
tabel stok sendiri.

### 19.4 Integrasi model konsumen

```rust
use laravel::model::model;
use salakbali_laravel::{ContactId, HasContact};

#[model(table = "app_orders")]
pub struct AppOrder {
    pub id: i64,
    pub contact_id: Option<i64>,
}

impl HasContact for AppOrder {
    fn contact_id(&self) -> Option<ContactId> {
        self.contact_id.map(ContactId::new)
    }
}

let contact = contacts.for_owner(&app_order).await?;
```

Consumer memakai trait dan lookup owner; owner tidak mengenal `AppOrder`.

---

### C.7 Former PLAN section 20: table list

## 20. Lampiran: daftar tabel

| Package | Tabel |
| --- | --- |
| `salakbali` | `salakbali_contacts` |
| `nanasmadu` | `nanasmadu_items`, `nanasmadu_products`, `nanasmadu_variants`, `nanasmadu_modifier_groups`, `nanasmadu_modifiers`, `nanasmadu_prices` |
| `pisangambon` | `pisangambon_recipes`, `pisangambon_recipe_lines`, `pisangambon_modifier_effects` |
| `manggagedong` | `manggagedong_batches`, `manggagedong_batch_movements`, `manggagedong_fulfillments`, `manggagedong_fulfillment_lines`, `manggagedong_waste` |
| `jeruknipis` | `jeruknipis_outlets`, `jeruknipis_registers`, `jeruknipis_shifts`, `jeruknipis_cash_counts`, `jeruknipis_cash_movements` |
| `sirsakratu` | `sirsakratu_purchase_orders`, `sirsakratu_po_lines`, `sirsakratu_receipts`, `sirsakratu_receipt_lines`, `sirsakratu_bills`, `sirsakratu_bill_payments` |
| `markisaungu` | `markisaungu_tiers`, `markisaungu_members`, `markisaungu_point_entries` |
| `lecibangkok` | `lecibangkok_orders`, `lecibangkok_order_lines`, `lecibangkok_line_modifiers`, `lecibangkok_payments`, `lecibangkok_refunds`, `lecibangkok_order_discounts`, `lecibangkok_order_events` |
| `jambubiji` | `jambubiji_balances`, `jambubiji_claims`, `jambubiji_movements` |
| `nanasmuda` | `nanasmuda_coupons`, `nanasmuda_redemptions` |
| `matchalatte` | `matchalatte_day_closes`, `matchalatte_stocktakes`, `matchalatte_stocktake_lines`, `matchalatte_reconciliations`, `matchalatte_reconciliation_findings`, `matchalatte_report_snapshots`, `matchalatte_onboarding_runs` |

Tidak ada tabel untuk `dukupalembang` dan `sawomatang`.
