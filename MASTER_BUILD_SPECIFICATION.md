# MASTER BUILD SPECIFICATION: matchalatte-laravel

Status: consolidated specification rebuilt 2026-12-16 from `PLAN.md` (design
archive), `docs/specification.md` (shipped contract at 0.2.8), the current
implementation, and the operator feature decisions of 2026-12-16. This file is
now the single product specification for the next development cycle. `PLAN.md`
remains the historical design record; where this file and PLAN.md disagree,
this file governs new work and PLAN.md is updated or annotated in the same
change.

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

### 2.2 What matchalatte cannot do

By design (locked decisions, PLAN sections 1, 2, and 12):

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
   `low_stock` calls from PLAN section 12.5 are added (section 8.3).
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
allocation follows PLAN section 10 (subtotal, discount allocated pro-rata with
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
deadline. Earning is currently disabled (section 8.1 opens it). Points are
integers, not money; the member balance is a cache and the entry ledger is
truth; tier derives from lifetime earned total.

### 6.8 Cross-domain operations

Implemented: `onboard_outlet` (creates outlet and first register through their
owner, then writes the run row), `close_day`, `open_stocktake`,
`close_stocktake` (posts each variance once through the ledger),
`reconcile` (immutable findings written with the run, never recomputed), and
report snapshots (immutable, first write wins per key). Repeated shift IDs in
day close, reconcile, and snapshot inputs are read once per run.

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

## 8. Specified next features (approved 2026-12-16, not yet implemented)

### 8.1 Loyalty earning becomes configurable

Requirement: the cashier earning rate is driven by matchalatte configuration
instead of the hardcoded zero in `Cafe::with_config`.

- New configuration key `points_per_100_minor` (env
  `MATCHALATTE_POINTS_PER_100_MINOR`), threaded into the cashier config built
  by `Cafe::with_config`. Negative values are rejected with
  `CafeError::InvalidConfig`.
- Default remains `0` until the operator sets a rate, preserving 0.2.8
  behavior; earning is then active on fulfillment through the cashier owner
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

Requirement: the three calls named in PLAN section 12.5 plus real period
reads.

- `Orders::open_orders(outlet_id)` returns the outlet's not-yet-paid orders
  (statuses `draft` and `confirmed`) as contract views. If the cashier has no
  by-outlet open-order query, add it in `lecibangkok` first.
- `Reports::sales_daily(business_date)` aggregates one calendar date's sales
  into a daily summary view. Orders are matched by their recorded timestamp
  falling on that date; timezone conversion is out of scope for this feature
  unless the owner timestamps provide it.
- `Reports::low_stock()` lists stocked items whose ledger balance is at or
  below their item threshold. The threshold is per-item owner data in
  `nanasmadu`; if no threshold field exists, add it there first. Items without
  a threshold are never reported as low.
- Period reads become functional: `snapshot` and `reconcile` honor
  `period_start`/`period_end` as a timestamp filter in addition to explicit
  shift IDs. When both are supplied, the period bounds the orders read from
  those shifts (intersection); repeated shift IDs still count once.
- Tests: daily summary matches a hand-built fixture day, low-stock respects
  thresholds and ignores prepared/service items, period filtering excludes
  out-of-range orders, and shift-only behavior is unchanged when no period
  filter is supplied.

### 8.4 Own events and database-enforced single open stocktake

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
| `MATCHALATTE_CURRENCY` | `IDR` | Stored only | Applied (8.2) |
| `MATCHALATTE_TAX_RATE_BPS` | `1100` | Stored only | Applied (8.2) |
| `MATCHALATTE_SERVICE_CHARGE_BPS` | `0` | Stored only | Applied (8.2) |
| `MATCHALATTE_ROUNDING` | `half_up` | Stored only | Applied (8.2) |
| `MATCHALATTE_RESERVATION_MODE` | `none` | Applied (`none` or `claim`; other values rejected) | Unchanged |
| `MATCHALATTE_ORDER_HOLD_MINUTES` | `15` | Applied (clamped to one day, converted to seconds) | Unchanged |
| `MATCHALATTE_POINTS_PER_100_MINOR` | `0` (specified next) | Does not exist; earning hardcoded off | Applied (8.1) |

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
- Loyalty earning is off and money configuration is stored-only until
  sections 8.1 and 8.2 land.
- No events of its own and query-checked stocktake uniqueness until
  section 8.4 lands.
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
2. **Money-config owner surfaces.** Whether `lecibangkok` and `jeruknipis`
   already accept currency, tax, service, and rounding values, or need
   bottom-up revisions first (implementation prerequisite for 8.2).
3. **`low_stock` threshold source.** Per-item threshold in `nanasmadu` is the
   specified source; if absent, the lower package gains it first (8.3).
4. **Period timestamp semantics.** Which recorded timestamp defines a
   business day for `sales_daily` and period filters, and how calendar dates
   map to it (8.3).
5. **Next release version.** Typed-ID changes already merged are breaking for
   callers passing raw `i64`; per PLAN versioning a breaking change raises
   the minor during 0.x. The version number is an operator decision at
   release time, under the release hold below.
6. **AGENTS.md path wording (C1).** The target `AGENTS.md` still describes
   sibling dependencies as path dependencies while the manifest uses registry
   versions. Operator deferred this decision on 2026-12-16; the manifest
   behavior stands and the text is to be reconciled in a later change.

## 13. Conventions

- Locked decisions from PLAN section 2 stand: Laravel for Rust ecosystem by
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
last, following PLAN section 15.2. Prerequisites per crate: lower crates
available on crates.io, dry run green, README/LICENSE/CHANGELOG present, no
path dependencies in the published manifest. Publishing, tagging, and GitHub
releases require explicit operator confirmation for the exact crate and
version; a dry run is a gate, never authorization.

Current status: **release hold** (operator instruction, 2026-12-16: do not
release yet, much work remains). This specification is the work program for
that remaining work.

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

From PLAN section 2: Laravel for Rust ecosystem by default; `jambubiji` is
the quantity kernel and `nanasmuda` the only discount engine; full
package-name prefixes; task ownership follows state ownership; matchalatte
owns only cross-domain operational state; public API is matchalatte-owned
DTOs, IDs, enums, errors, and events without dependency types; SQLite for
tests with PostgreSQL/MySQL for CI and production; integer minor-unit money;
one Cargo project per package; topological staged publishing after gates;
fruit-stem crate names that do not imply function; backend scope excludes UI
and authorization; every consumer operation goes through the `Cafe` API.

## Appendix B. Traceability to PLAN.md

| This specification | PLAN.md origin |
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
