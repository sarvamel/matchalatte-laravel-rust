# Compatibility

Reference summary for `matchalatte-laravel` 0.1.0 (`612e14a`). The full detail lives in
[docs/compatibility.md](../../../../docs/compatibility.md).

## Versions

| Item | Value |
| --- | --- |
| Package/library | `matchalatte-laravel` 0.1.0 / `matchalatte_laravel` |
| MSRV / edition | Rust 1.99 / 2024 |
| Framework dep | `laravel-rust` 0.3.0 (feature `database`) |
| Domain deps | twelve cafe packages at `0.1.0` from crates.io |
| License | MIT |
| Published | no, not yet on crates.io; use a path dependency |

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

- D-001: not published to crates.io yet.
- D-002: `sell` is a composition, not one transaction, and not idempotent as a whole.
- D-003: fixed in this pass (`open_shift` added to the contract).
- D-004: one open stocktake per outlet is query-checked, not unique-indexed.
- D-005: config `currency`, tax, service charge, and rounding are stored, not applied.
- D-006: cashier loyalty earning is `points_per_100_minor: 0`.
- D-007: reconciliation and snapshot periods are labels; reads use `shift_ids`.
- D-008: no crate-owned events by decision.
