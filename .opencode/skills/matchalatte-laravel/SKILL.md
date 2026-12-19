---
name: matchalatte-laravel
description: Use when wiring or using the matchalatte-laravel 0.2.8 cafe backend in a Laravel for Rust application: registering every cafe provider, selling through Cafe or its sub-services, receiving stock, producing batches, closing shifts and days, stocktakes, reconciliation, or report snapshots with only matchalatte types in consumer code.
---

# matchalatte-laravel usage

`matchalatte-laravel` is the core backend engine for a coffee shop with full abstraction.
It composes the cafe domain packages behind one `Cafe` facade whose types all
belong to this crate. It owns no order, stock, or catalogue state; each use case calls
the package that owns that state. It also owns the cross-domain operational domain:
day closes, stocktakes, reconciliations, report snapshots, and onboarding runs.

Package `matchalatte-laravel` `0.2.8` (library `matchalatte_laravel`), commit `de42b1e`, Rust 1.99,
edition 2024. The crate is published to crates.io; install the registry version. This skill is
the short path; the source and docs are the authority.

## Use it when

- You need every cafe provider registered with one `register(providers)` call.
- You need to sell, receive stock, produce batches, close shifts, or run day operations
  from consumer code that imports only `matchalatte_laravel`.
- You need onboarding, day close, stocktake, reconciliation, or report snapshots.

## Do not use it when

- You need HTTP routes, auth, authorization, UI, schedules, or queues. The consumer
  application owns those.
- You need a domain rule that belongs to a lower package (price resolution, coupon
  rules, ledger safety). Call that package's own surface instead.

## Fast path

1. Add the registry dependency with one driver feature, and a `laravel-rust` driver dependency.
2. Register with `matchalatte_laravel::register(providers)` and run `laravel migrate`.
3. Build `Cafe::new()` (or `Cafe::with_config(..)`), then use `cafe.orders()`,
   `cafe.catalog()`, `cafe.kitchen()`, `cafe.procurement()`, `cafe.outlets()`,
   `cafe.loyalty()`, `cafe.operations()`, and `cafe.reports()`.
4. Sell in one call with `cafe.sell(SaleInput)`, or drive the manual order steps.
5. Close the day with `operations()` and `reports()`; map `CafeError` at your boundary.

## Core rules

- Consumer code imports only `matchalatte_laravel`: no lower package type, module, or
  error appears in a public signature. Every operation the consumer needs goes through
  the `matchalatte` API; a missing operation is added to this contract, not worked
  around with a lower package import. The one documented exception is the framework
  `Timestamp` in period fields.
- `pay`, `fulfill`, and `refund` are executed by the cashier; this crate writes no order
  transition itself.
- Operational rows store status, period, and aggregates only, never copies of lower records.
- Idempotency keys make retries return the stored result: payment keys, refund keys,
  day-close keys, stocktake keys, reconciliation keys, snapshot keys, onboarding keys.
- `sell` is not one transaction and is not idempotent as a whole; attach
  `NewPayment::key(..)` or drive the manual steps for retry-safe sales.
- Coupons applied through `Cafe` redeem with the order as redeemer, so per-user limits
  count orders on this surface.
- `Cafe` does not open shifts. Cross-domain tasks dispatch crate events after
  commit: `DayClosed`, `StocktakeClosed`, `ReconciliationCompleted`,
  `ReportSnapshotWritten`, `OnboardingCompleted`.
- Config fields `currency`, `tax_rate_bps`, `service_charge_bps`, and `rounding` are
  stored but not applied to the cashier. Loyalty earning follows
  `MATCHALATTE_POINTS_PER_100_MINOR` (default `0` earns nothing; negative values
  are rejected at construction).

## Read next

- [README.md](../../../README.md)
- [Specification](../../../docs/specification.md)
- [Development direction](../../../docs/development-direction.md)
- [Introduction](../../../docs/introduction.md)
- [Installation](../../../docs/installation.md)
- [Usage](../../../docs/usage.md)
- [Architecture](../../../docs/architecture.md)
- [Errors](../../../docs/errors.md)
- [Compatibility](../../../docs/compatibility.md)
- [References](references/api.md)
- [Recipes](references/recipes.md)
- [Pitfalls](references/errors-and-pitfalls.md)
- [Internals](references/internals.md)
- [Compatibility reference](references/compatibility.md)
- [Evidence](references/evidence.md)
