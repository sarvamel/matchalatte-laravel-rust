<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-lockup-dark.svg">
    <img src="assets/logo-lockup.svg" alt="matchalatte" width="420">
  </picture>
</p>

# matchalatte-laravel

The core backend engine for a coffee shop, with full abstraction, for
[Laravel for Rust](https://crates.io/crates/laravel-rust): one `Cafe` that unifies
catalogue, kitchen, stock, purchasing, outlets, loyalty, orders, and cross-domain
operational tasks.

> **Status 0.2.8.** The public contract (`src/structs/`), `Cafe` with one
> sub-service per area, the one-call `sell` flow, and the operational domain
> (`Operations`, `Reports`) are implemented and tested. The crate is published
> on crates.io at `0.2.8`.

## Status

| Field | Value |
| --- | --- |
| Version | `0.2.8` |
| Rust | `1.99` |
| Framework | `laravel-rust` `0.3.0` (feature `database`) |
| Database | SQLite, PostgreSQL, or MySQL through crate features |
| Maintenance | Experimental; the 0.x API may change |
| License | MIT |

## What this is

This crate is the backend engine a coffee shop application runs on. It owns
the public contract for consumer applications (typed IDs, inputs, views,
enums, `CafeError`), registers every cafe package provider, reads
`MATCHALATTE_*` configuration, and stores the operational state that has no
lower owner: day close, stocktake, reconciliation, report snapshots, and
onboarding.

`Cafe` owns no order, stock, or catalogue state. Every use case runs through
the package that owns that state; this crate sequences the calls, maps records
into contract types, and stores only cross-domain operational state.

This contract supports building a complete, functional coffee shop management
system in a consumer application. The consumer application adds HTTP, auth,
authorization, UI, scheduling, and queues. See
[Specification](docs/specification.md).

## What it is for

- Sell in one call (`Cafe::sell`) or drive each order step itself.
- Receive deliveries, produce batches, and close shifts through one service.
- Run cross-domain tasks: onboarding, day close, stocktake, reconciliation,
  snapshots.
- Install every cafe package provider and migration without wiring them by hand.

## Requirements

- Rust `1.99+` (`Cargo.toml:5`).
- `laravel-rust` `0.3.0` with the `database` feature (`Cargo.toml:42`).
- One driver feature: `sqlite`, `postgres`, or `mysql` (`Cargo.toml:58-61`).
- The cafe domain packages declared at `0.1.8` in `Cargo.toml:45-54`; Cargo
  resolves compatible `0.1.x` releases from crates.io.
- A database; no external network service.

## Installation

Install the published crate and select one driver feature:

```toml
[dependencies]
matchalatte-laravel = { version = "0.2.8", features = ["sqlite"] }
laravel-rust = { version = "0.3.0", features = ["database-sqlite"] }
```

Replace `sqlite`/`database-sqlite` with `postgres` or `mysql` for your driver.
Full steps are in [docs/installation.md](docs/installation.md).

## Quick start

Register every provider and run the migrations, then onboard the first outlet
and register:

```rust
use laravel::Application;
use matchalatte_laravel::register;

fn app() -> Application {
    Application::configure()
        .with_providers(|providers| {
            register(providers);
        })
        .create()
}
```

Run the migrations (in this repo: `cargo run -p playground -- migrate`), then:

```rust
use matchalatte_laravel::{Cafe, NewOnboarding, OnboardingStatus};

let run = Cafe::new()
    .operations()
    .onboard_outlet(NewOnboarding::new(
        "onboard-1", "outlet-a", "Outlet A", "Asia/Jakarta", "IDR", "front",
    ))
    .await?;

assert_eq!(run.status, OnboardingStatus::Completed);
assert!(run.outlet_id.get() > 0 && run.register_id.get() > 0);
```

`onboard_outlet` is idempotent by key; the same key returns the stored run.

## Core concepts

`Cafe` holds the configured cashier and returns one sub-service per area. There
is no giant struct.

| Sub-service | Use cases |
| --- | --- |
| `orders()` | Open, lines, coupon, confirm, pay, fulfillment, refund, void, totals, lookups. |
| `catalog()` | Find a catalogue item. |
| `contacts()` | Create and find contacts. |
| `kitchen()` | Plan and complete production batches. |
| `procurement()` | Receive a delivery and post it to the ledger. |
| `outlets()` | Close a shift and reconcile drawer cash. |
| `loyalty()` | Expire points. |
| `operations()` | Onboarding, day close, stocktake, reconciliation. |
| `reports()` | Sales summary and report snapshots. |

Every type a caller sees belongs to this crate. No domain package type appears
in a public signature. The documented exception is the `laravel::time::Timestamp`
framework type in the period fields of `NewReconciliation` and
`NewReportSnapshot` and the validity-window fields of `NewPrice`
(`starts_at`, `ends_at`).

`Orders` is a thin surface over the cashier: the DTOs belong to this crate,
while order transitions, payment, fulfillment, and refund are executed by the
cashier. `Cafe::sell` runs open, line, confirm, pay, and fulfill in sequence without
writing order state itself. Operational state is stored in `matchalatte_*`
tables as status, period, and aggregates, never as copies of order, stock, or
catalogue records.

## Usage

### Sell in one call

```rust
use matchalatte_laravel::{
    Cafe, Channel, ItemId, NewOrder, NewPayment, OutletId, PaymentMethod, RegisterId, SaleInput,
    SaleLine, ShiftId,
};

let result = Cafe::new()
    .sell(SaleInput::new(
        NewOrder::new(
            OutletId::new(1), RegisterId::new(1), ShiftId::new(7), Channel::DineIn, "IDR",
        ),
        SaleLine::new(ItemId::new(42), 2),
        NewPayment::new(PaymentMethod::Cash, 20_000, "IDR").key("sale-1:pay"),
    ))
    .await?;

assert_eq!(result.order.status, matchalatte_laravel::OrderStatus::Fulfilled);
```

`SaleInput::new` adds one line and requests fulfillment; `.line(..)` adds more
lines and `.without_fulfillment()` skips fulfillment. For per-step control, use
`open`, `add_line`, `apply_coupon`, `confirm`, `pay`, `fulfill`, `refund`, and
`void` on `Orders`. See [docs/usage.md](docs/usage.md) for the remaining tasks.

## API summary

| Type | Methods |
| --- | --- |
| `Cafe` | `new`, `with_config`, `config`, `orders`, `catalog`, `contacts`, `kitchen`, `procurement`, `outlets`, `loyalty`, `operations`, `reports`, `sell`. |
| `Orders` | `open`, `add_line`, `apply_coupon`, `confirm`, `pay`, `fulfill`, `refund`, `void`, `totals`, `get`, `find`, `for_shift`. |
| `Operations` | `onboard_outlet`, `close_day`, `open_stocktake`, `close_stocktake`, `reconcile`. |
| `Reports` | `sales_summary`, `snapshot`. |
| `Catalog`, `Kitchen`, `Procurement`, `Outlets`, `Loyalty`, `Contacts` | `create_item`, `create_product`, `add_variant`, `set_price`, `find_item`; `create_recipe`, `activate_recipe`, `produce`, `complete`; `create_purchase_order`, `order_purchase_order`, `receive`; `open_shift`, `close_shift`; `expire`; `create`, `find`. |

## Configuration

`MatchalatteConfig` is read from `MATCHALATTE_*` environment variables.

| Key | Default | Meaning |
| --- | --- | --- |
| `MATCHALATTE_CURRENCY` | `IDR` | Default currency. |
| `MATCHALATTE_TAX_RATE_BPS` | `1100` | Outlet tax rate in basis points. |
| `MATCHALATTE_SERVICE_CHARGE_BPS` | `0` | Service charge in basis points. |
| `MATCHALATTE_ROUNDING` | `half_up` | Rounding rule name. |
| `MATCHALATTE_RESERVATION_MODE` | `none` | `none` or `claim`; other values are rejected. |
| `MATCHALATTE_ORDER_HOLD_MINUTES` | `15` | Claim hold length, clamped to `0..=1440` minutes. |
| `MATCHALATTE_POINTS_PER_100_MINOR` | `0` | Loyalty points per 100 minor units paid; negative values are rejected. |

`Cafe::with_config` applies `reservation_mode`, `order_hold_minutes`, and
`points_per_100_minor` to the cashier. A negative points rate is rejected with
`InvalidConfig`; `0` disables earning. The `currency`, `tax_rate_bps`,
`service_charge_bps`, and `rounding` fields are stored and returned by
`config()` but are not applied when the cashier is built at 0.2.8. `Cafe::new`
uses `MatchalatteConfig::default()`.

## Errors

Every use case failure surfaces as `CafeError`. Domain package errors are mapped
at the boundary; dependency error types never appear in the enum.

| Variant | When | Recovery |
| --- | --- | --- |
| `InvalidConfig` | A config value is not accepted. | Fix the value and rebuild `Cafe`. |
| `InvalidInput` | An input field was rejected. | Fix the input. |
| `NotFound` | The record does not exist. | Fix the ID or create the record. |
| `Conflict` | The request conflicts with state. | Use another key or finish the old state first. |
| `Rejected` | The transition or quantity is not allowed. | Change the order or the value. |
| `Unavailable` | A needed resource is missing. | Provide the resource and retry. |
| `Backend` | An unclassified lower failure. | Read the message; no automatic retry. |

Details are in [docs/errors.md](docs/errors.md).

## Boundaries

- `sell` is not one transaction; if a later step fails, the opened order
  remains.
- `sell` does not attach a payment idempotency key by itself; use the manual
  flow with `NewPayment::key` for retry-safe sales.
- One open stocktake session per outlet is enforced by a database unique
  index.
- `onboard_outlet` creates the outlet and register before writing the run row;
  a failure writing the run does not undo either row.
- `reconcile` stores the period but reads by `shift_ids`, not by a time filter.
- Cross-domain tasks dispatch crate events after commit (`DayClosed`,
  `StocktakeClosed`, `ReconciliationCompleted`, `ReportSnapshotWritten`,
  `OnboardingCompleted`); domain events come from the owning packages.
- One order carries one currency; there is no exchange-rate conversion.

## Compatibility

| Consumer | Supported | Notes |
| --- | --- | --- |
| Rust | `1.99+` | `rust-version` in `Cargo.toml:5`. |
| `laravel-rust` | `0.3.0` | Feature `database`; the application picks the driver. |
| SQLite / PostgreSQL / MySQL | crate features | SQLite in tests; PostgreSQL and MySQL through CI. |

## Non-goals

- HTTP routes, controllers, middleware, and request serialization.
- Authentication, sessions, roles, and authorization.
- UI, templates, and frontend assets.
- Schedules and queues; the application calls use cases on its own schedule.
- A second source of truth for orders, stock, catalogue, or cash.

## Documentation

- [Specification](docs/specification.md): position, contract, invariants, and boundaries.
- [Introduction](docs/introduction.md): identity and first steps.
- [Installation](docs/installation.md): dependencies, provider, migrations.
- [Usage](docs/usage.md): sales, operational, and reporting tasks.
- [Errors](docs/errors.md): every `CafeError` variant and recovery.
- [Architecture](docs/architecture.md): behavior model, tables, transactions.
- [Compatibility](docs/compatibility.md): versions, drivers, CI, and publishing.
- `MASTER_BUILD_SPECIFICATION.md`, `CONTRIBUTING.md`: product specification and contribution gates.

## License

MIT. See [LICENSE.md](LICENSE.md).
