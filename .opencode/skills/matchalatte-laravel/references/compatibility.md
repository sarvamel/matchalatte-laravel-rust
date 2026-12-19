# Compatibility

Reference summary for `matchalatte-laravel` 0.2.8 (`de42b1e`). The full detail lives in
[docs/compatibility.md](../../../../docs/compatibility.md).

## Versions

| Item | Value |
| --- | --- |
| Package/library | `matchalatte-laravel` 0.2.8 / `matchalatte_laravel` |
| MSRV / edition | Rust 1.99 / 2024 |
| Framework dep | `laravel-rust` 0.3.0 (feature `database`) |
| Domain deps | cafe packages at `0.1.8` from crates.io |
| License | MIT |
| Published | yes, on crates.io; install the registry version |

## Features and drivers

| Feature | Effect |
| --- | --- |
| `sqlite` | forwards to `laravel-rust/database-sqlite` |
| `postgres` | forwards to `laravel-rust/database-postgres` |
| `mysql` | forwards to `laravel-rust/database-mysql` |

No default driver feature; the application selects its driver. docs.rs uses `sqlite`.

## CI

fmt, clippy `-D warnings`, sqlite tests and doctests, all-features check, rustdoc
`-D warnings`, publish dry-run; postgres and mysql service jobs; playground smoke
test; MSRV 1.99 check; package file list.

## Known boundaries

- D-001: resolved; the crate is published to crates.io at 0.2.8.
- D-002: `sell` is a composition, not one transaction, and not idempotent as a whole.
- D-003: fixed in this pass (`open_shift` added to the contract).
- D-004: resolved; one open stocktake per outlet is enforced by a generated-column unique index.
- D-005: config `currency`, tax, service charge, and rounding are stored, not applied.
- D-006: resolved; cashier loyalty earning follows `MATCHALATTE_POINTS_PER_100_MINOR` (default `0`).
- D-007: reconciliation and snapshot periods are labels; reads use `shift_ids`.
- D-008: resolved; the crate dispatches its own after-commit events for cross-domain tasks.
- D-009: migration `...000900...` creates six operational tables in one migration; on MySQL a partway failure can leave a partial schema. The shipped migration is not edited (forward-only); splitting is deferred.
