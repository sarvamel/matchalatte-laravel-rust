# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### Added

- `MATCHALATTE_POINTS_PER_100_MINOR` configuration. `Cafe::with_config` applies
  the rate to the cashier and rejects negative values with
  `CafeError::InvalidConfig`. The default remains `0`, so loyalty earning stays
  off until a rate is set; earning at payment and its reversal on refund follow
  the cashier owner flow.
- Crate events `DayClosed`, `StocktakeClosed`, `ReconciliationCompleted`,
  `ReportSnapshotWritten`, and `OnboardingCompleted`, dispatched after the
  owning write commits and only when the operation recorded a new row.
- Database-enforced one open stocktake per outlet (migration
  `2027_01_10_001100_matchalatte_enforce_one_open_stocktake`); a lost insert
  race surfaces as `CafeError::Conflict`.
- Coupon redemption through `Orders::apply_coupon` now counts per member or
  customer (derived from the order) instead of per order, so per-user limits
  apply across orders. Cashier failures from the coupon, money, unit,
  ledger, kitchen, recipe, loyalty, and outlet packages are classified into
  specific `CafeError` categories instead of one generic backend failure.

### Fixed

- Concurrent stocktake closes: the close now claims the session with a
  conditional update inside the transaction, so only the winning caller
  posts the variances and dispatches `StocktakeClosed`; a losing caller
  returns the closed session without posting again.

## 0.2.8 - 2026-12-15

### Changed

- Bump crate and internal dependency versions for release consistency.
- Correct the README version, registry status, install path, dependency versions, and
  `Timestamp` exception, and remove the stale development-direction link.

## 0.2.0 - 2026-12-15

### Added

- Consumer-complete `Cafe` surface: contacts (`create`, `find`), shift opening
  (`Outlets::open_shift`), catalogue writes (`create_item`, `create_product`,
  `add_variant`, `set_price`), purchase order creation (`create_purchase_order`,
  `order_purchase_order`), and recipe creation (`create_recipe`, `activate_recipe`),
  so every consumer operation goes through the `matchalatte` API.
- End-to-end chain test (`tests/chain.rs`) driving receive, produce, sell, refund,
  and shift close entirely through `Cafe`.
- Documentation set: specification, development direction, introduction,
  installation, usage, errors, and compatibility, plus a package usage skill.

### Changed

- Move the public contract to `src/structs/` with one declaration per file, every enum under
  `src/structs/enums/`, and a resource directory for a resource with several structs.
- Hold one implementation per file in the engine; a task keeps its private helpers in the task
  file, and a surface with several tasks becomes a directory named after it.
- Record the realised contract and engine trees in `docs/architecture.md`.
- Remove package-count wording from the README and package documentation.

## 0.1.0 - 2026-12-11

### Added

- Initial package scaffold from the `everything-laravel-rust` template.
- `Cafe` facade with one sub-service per area (`orders`, `catalog`, `kitchen`,
  `procurement`, `outlets`, `loyalty`, `operations`, `reports`) and the composed `sell` flow.
- Public contract in `src/api/`: typed IDs, inputs, views, enums, and `CafeError`, with no
  lower package type in a public signature.
- Order use cases over the cashier: open, add line, coupon, confirm, pay, fulfill, refund,
  totals, lookup, and per-shift reads.
- Operational domain with `matchalatte_day_closes`, `matchalatte_stocktakes`,
  `matchalatte_stocktake_lines`, `matchalatte_reconciliations`,
  `matchalatte_reconciliation_findings`, `matchalatte_report_snapshots`, and
  `matchalatte_onboarding_runs`.
- Day close, stocktake, reconciliation, report snapshot, and onboarding use cases; owner
  writes go through the package that owns the state. A reconciliation run and its findings
  are written together and never recomputed, so a retried key returns the same result.
- A shift identifier that repeats in a close, reconciliation, or snapshot input is read
  once, so totals and findings are not doubled.
