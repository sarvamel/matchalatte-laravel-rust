# Compatibility

Version evidence for `matchalatte-laravel` 0.2.8.
The crate is published on crates.io at `0.2.8` (tag `v0.2.8`, 2026-12-15).

## Versions

| Item | Value | Source |
| --- | --- | --- |
| Package | `matchalatte-laravel` 0.2.8 | `Cargo.toml:1-3` |
| Library | `matchalatte_laravel` | `Cargo.toml:22-24` |
| MSRV / edition | Rust 1.99 / 2024 | `Cargo.toml:4-5` |
| Framework dep | `laravel-rust` 0.3.0 with feature `database` | `Cargo.toml:41-42` |
| Workspace deps | `serde 1`, `thiserror 2` (lock: `serde 1.0.230`, `thiserror 2.0.21`) | `Cargo.toml:43-44`, `Cargo.lock` |
| Domain deps | cafe packages at `0.1.8` from crates.io | `Cargo.toml:45-54` |
| License | MIT | `Cargo.toml:7`, `LICENSE.md` |
| Lints | `unsafe_code = "forbid"`, `missing_docs = "warn"`, clippy `dbg_macro`/`todo`/`unimplemented` = `"warn"` | `Cargo.toml:29-36` |

## Features and drivers

| Feature | Effect | Source |
| --- | --- | --- |
| `sqlite` | forwards to `laravel-rust/database-sqlite` | `Cargo.toml:58-61` |
| `postgres` | forwards to `laravel-rust/database-postgres` | `Cargo.toml:58-61` |
| `mysql` | forwards to `laravel-rust/database-mysql` | `Cargo.toml:58-61` |

No default driver feature. The application selects its driver; the package
features exist so the crate can build on its own for CI, docs.rs, and
`cargo publish`. docs.rs metadata uses `sqlite` (`Cargo.toml:63-64`).

## CI coverage

From [`.github/workflows/ci.yml`](../.github/workflows/ci.yml):

- `test`: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test -p matchalatte-laravel --all-targets --features sqlite`,
  `cargo test -p matchalatte-laravel --doc --features sqlite`,
  `cargo check -p matchalatte-laravel --all-features`,
  `cargo doc --workspace --no-deps --all-features` with
  `RUSTDOCFLAGS="-D warnings"`, and `cargo publish -p matchalatte-laravel --dry-run --features sqlite`.
  The workflow sets `RUST_MIN_STACK=16777216` because the chain test overflows the default
  2 MiB test-thread stack.
- `postgres`: PostgreSQL 18 service, tests and doctests with `--features postgres`.
- `mysql`: MySQL 8.4 service, tests and doctests with `--features mysql`.
- `playground`: smoke test.
- `msrv`: Rust 1.99.0 check, including the postgres feature.
- `package`: `cargo package -p matchalatte-laravel --list`.

## Public surface

- Facade: `Cafe` (`new`, `with_config`, `config`, `orders`, `catalog`,
  `contacts`, `kitchen`, `procurement`, `outlets`, `loyalty`, `operations`,
  `reports`, `sell`) and the sub-services `Orders`, `Catalog`, `Contacts`,
  `Kitchen`, `Procurement`, `Outlets`, `Loyalty`, `Operations`, `Reports`.
- Wiring: `register(providers)` and `MatchalatteServiceProvider`.
- Config: `MatchalatteConfig` (`MATCHALATTE_*`).
- Contract types: typed IDs, enums (`Channel`, `OrderStatus`, `PaymentMethod`,
  `ItemKind`, `BatchStatus`, `ShiftStatus`, `OnboardingStatus`,
  `ReconciliationStatus`, `StocktakeStatus`, `ReportKind`, `StockMode`,
  `ContactKind`, `PurchaseOrderStatus`), inputs (`NewOrder`, `NewLine`,
  `NewPayment`, `NewRefund`, `SaleInput`, `SaleLine`, `NewBatch`, `NewReceipt`,
  `NewReceiptLine`, `NewDayClose`, `NewStocktake`, `StocktakeCount`,
  `NewReconciliation`, `NewOnboarding`, `NewReportSnapshot`, `NewItem`,
  `NewProduct`, `NewVariant`, `NewPrice`, `NewContact`, `NewShift`,
  `NewPurchaseOrder`, `NewPurchaseOrderLine`, `NewRecipe`, `NewRecipeLine`),
  and views (`OrderView`, `LineView`, `PaymentView`, `RefundView`,
  `DiscountView`, `TotalsView`, `FulfillmentView`, `FulfillmentLineView`,
  `SaleResult`, `ItemView`, `ProductView`, `VariantView`, `PriceView`,
  `ContactView`, `ShiftView`, `BatchView`, `BatchMovementView`, `RecipeView`,
  `ReceiptView`, `PurchaseOrderView`, `PurchaseOrderLineView`,
  `ShiftSummaryView`, `ExpiredPointsView`, `DayCloseView`, `StocktakeView`,
  `StocktakeLineView`, `ReconciliationView`, `ReconciliationFindingView`,
  `OnboardingView`, `SalesSummaryView`, `ReportSnapshotView`).
- Errors: `CafeError`, `CafeResult`. Events: `DayClosed`, `StocktakeClosed`,
  `ReconciliationCompleted`, `ReportSnapshotWritten`, `OnboardingCompleted`.

## Known boundaries at 0.2.8

| ID | Status | Detail |
| --- | --- | --- |
| D-001 | resolved | The crate is published on crates.io at `0.2.8`; install with `version = "0.2.8"`. |
| D-002 | open | `sell` is a composition, not one transaction, and is not idempotent as a whole. |
| D-003 | fixed in this pass | `Cafe` had no open-shift surface; `Outlets::open_shift` now opens shifts through the contract. |
| D-004 | resolved | One open stocktake per outlet is enforced by a generated-column unique index (migration `2027_01_10_001100_matchalatte_enforce_one_open_stocktake`). |
| D-005 | open | Config fields `currency`, tax, service charge, and rounding are stored but not applied to the cashier. |
| D-006 | resolved | Loyalty earning follows `MATCHALATTE_POINTS_PER_100_MINOR`; the default `0` keeps earning off. |
| D-007 | open | Reconciliation and snapshot periods are stored labels; reads use `shift_ids`. |
| D-008 | resolved | The crate dispatches its own after-commit events for cross-domain tasks; domain events stay with their owning packages (see `docs/architecture.md`). |
| D-009 | open | Migration `2027_01_10_000900_matchalatte_create_operational_tables` creates six operational tables in one migration. On MySQL, DDL commits implicitly, so a failure partway through can leave a partial schema. The migration shipped in 0.2.8 and is not edited (forward-only migrations); splitting it is deferred to a future version decision. |

Source: [`src/lib.rs:25-41`](../src/lib.rs#L25-L41).
