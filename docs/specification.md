# Specification

`matchalatte-laravel` 0.2.8 is the core backend engine for a coffee shop
with full abstraction. It composes the cafe domain packages into one public
contract, `Cafe`, so a consumer application can build a complete, functional coffee
shop management system on top of it. The design authority is
`MASTER_BUILD_SPECIFICATION.md`, which incorporates the former `PLAN.md`
design archive in its Appendix C; this page states the shipped contract at
0.2.8.

## Position

- One registration entry point: `register(providers)` registers every cafe package
  provider in dependency order, then `MatchalatteServiceProvider` (its own
  migrations and config discovery).
- One public contract: every identifier, input, view, enum, and error a caller
  sees is owned by this crate (`src/structs/`). No lower package type, module, or
  error appears in a public signature.
- Cross-domain tasks with no single lower owner: day close, stocktake,
  reconciliation, report snapshots, and outlet onboarding.
- Operational state only: rows below store a period, a status, or an aggregate.
  This crate never copies an order, a stock balance, or a catalogue item owned by
  a lower package, and never writes lower-owned state directly; every write goes
  through the owning package service.

## Consumer boundary

From the consumer's point of view, **every operation goes through the
`matchalatte` API**. A consumer application does not import a lower package,
does not use a lower package type, and does not call a lower package service
directly. Each use case the consumer needs is exposed by `Cafe` or one of its
sub-services with this crate's own DTOs, IDs, views, and errors. When an
operation is missing from the `Cafe` surface, adding it to this contract is
work for this package, not for the consumer.

## What a consumer adds

The engine is complete for domain use cases. A consumer application supplies:

| Concern | Consumer responsibility |
| --- | --- |
| HTTP | Routes, controllers, request parsing, mapping `CafeError` to statuses |
| Auth | Users, sessions, login |
| Authorization | Roles and outlet access checks before calling a use case |
| UI | POS, admin, and report screens |
| Schedule and queue | Calling `loyalty().expire()`, snapshots, and print jobs on its own clock |
| Audit actor | Recording which staff contact performed an action |

## Principles

- **One source of truth per domain.** Stock quantity lives only in the
  `jambubiji` ledger; discounts only in the `nanasmuda` coupon engine; order
  state only in `lecibangkok`.
- **One-way dependencies.** Higher packages may know lower ones, never the
  reverse. Composition sits at the top.
- **Integer money and quantity.** Money is minor units; quantity is base units.
- **No HTTP in packages.** Domain errors carry no HTTP status; the consumer maps
  them.
- **Idempotent operations.** Important operations accept idempotency keys so a
  retry does not duplicate its effect.

## Public contract

`Cafe` holds the configured cashier and returns one sub-service per area. It is
not one large struct.

| Sub-service | Use cases |
| --- | --- |
| `orders()` | Open, add line, apply coupon, confirm, pay, fulfill, refund, void, totals, lookups |
| `catalog()` | Create items, products, variants, and prices; find an item |
| `contacts()` | Create and find staff, supplier, and customer contacts |
| `kitchen()` | Create and activate recipe versions; plan and complete a production batch |
| `procurement()` | Create and order purchase orders; receive a delivery |
| `outlets()` | Open a shift; close a shift and reconcile drawer cash |
| `loyalty()` | Expire points whose deadline passed |
| `operations()` | Onboard an outlet, close a day, open and close a stocktake, reconcile |
| `reports()` | Sales summary and immutable report snapshots |

`Cafe::sell(SaleInput)` composes open, line, confirm, pay, and fulfill in one
call. `SaleInput::new(order, line, payment)` starts with one line and requests
fulfillment; `.line(..)` adds lines and `.without_fulfillment()` skips the
fulfillment step.

Order transitions (`pay`, `fulfill`, `refund`) are executed by the cashier that
owns order state. `Orders` is a thin contract surface over it: DTOs belong to
this crate, transitions do not.

## Configuration

`MatchalatteConfig` is read from `MATCHALATTE_*` environment variables
(`src/config.rs`). `Cafe::with_config` applies `reservation_mode`
(`none` or `claim`), `order_hold_minutes` (clamped to `0..=1440` minutes), and
`points_per_100_minor` to the cashier. Negative points rates are rejected. The
`currency`, `tax_rate_bps`,
`service_charge_bps`, and `rounding` fields are stored and returned by
`config()` but are not applied when the cashier is built at 0.2.8.

| Key | Default | Meaning |
| --- | --- | --- |
| `MATCHALATTE_CURRENCY` | `IDR` | Default currency |
| `MATCHALATTE_TAX_RATE_BPS` | `1100` | Outlet tax rate in basis points |
| `MATCHALATTE_SERVICE_CHARGE_BPS` | `0` | Service charge in basis points |
| `MATCHALATTE_ROUNDING` | `half_up` | Rounding rule name |
| `MATCHALATTE_RESERVATION_MODE` | `none` | `none` or `claim`; other values are rejected |
| `MATCHALATTE_ORDER_HOLD_MINUTES` | `15` | Claim hold length in minutes |
| `MATCHALATTE_POINTS_PER_100_MINOR` | `0` | Loyalty points per 100 minor units paid; `0` disables earning |

## Operational domain

| Concept | Table | Invariant |
| --- | --- | --- |
| Day close | `matchalatte_day_closes` | One row per outlet and business date; idempotent by key |
| Stocktake | `matchalatte_stocktakes`, `matchalatte_stocktake_lines` | One open session per outlet; variances post through the ledger once |
| Reconciliation | `matchalatte_reconciliations`, `matchalatte_reconciliation_findings` | Immutable per key; findings are written with the run and never recomputed |
| Report snapshot | `matchalatte_report_snapshots` | Immutable; the same key returns the first snapshot |
| Onboarding | `matchalatte_onboarding_runs` | One run per outlet; the same key returns the stored run |

Shift ID lists in `close_day`, `reconcile`, and `Reports::snapshot` are read
once per run: a repeated shift ID does not count its orders twice.

## Invariants

1. A public signature never exposes a lower package type, module, or error.
2. `pay`, `fulfill`, and `refund` are executed by `lecibangkok`; this crate
   writes no order transition itself.
3. Every operational row is prefixed `matchalatte_` and copies no lower-owned
   record.
4. References to outlets, shifts, and items are opaque indexed IDs with no
   foreign key across packages.
5. A repeated idempotent call returns the stored result instead of writing
   again.
6. Every consumer operation is available through `Cafe` or a sub-service; no
   consumer code needs a lower package import.

## Known boundaries at 0.2.8

- `sell` is a composition, not one transaction: if a later step fails, the
  already opened order remains. `sell` does not attach a payment idempotency
  key by itself; the caller sets `NewPayment::key(..)` or drives the manual
  steps.
- One open stocktake per outlet is enforced by a generated-column unique index;
  the service check runs first and a lost insert race maps to the same
  `Conflict`.
- `onboard_outlet` creates the outlet and first register through their owner,
  then writes the run row; a failure writing the run does not undo either row.
- `reconcile` and `snapshot` store the period but read orders by `shift_ids`,
  not by a time filter.
- Loyalty earning is off unless `MATCHALATTE_POINTS_PER_100_MINOR` is set above
  `0`; `loyalty()` exposes expiry only.
- Cross-domain tasks dispatch crate events after the write commits: `DayClosed`,
  `StocktakeClosed`, `ReconciliationCompleted`, `ReportSnapshotWritten`, and
  `OnboardingCompleted`. Domain events for orders, stock, and shifts come from
  their owning packages and are not re-emitted.
- One order carries one currency; there is no exchange-rate conversion.

## Quality gates and publishing

A change is done only when the gates in `AGENTS.md` section 5 pass: formatting,
clippy with all features, tests on SQLite, and rustdoc without warnings.
Publishing follows the topological order in `MASTER_BUILD_SPECIFICATION.md` section 15, with this
crate last, and waits for explicit operator approval.
