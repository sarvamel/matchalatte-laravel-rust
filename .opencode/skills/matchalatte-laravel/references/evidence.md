# Evidence

## Scope boundary

- In scope: `matchalatte-laravel` 0.2.8 (`/root/project/matchalatte-laravel-rust`) source,
  tests, migrations, Cargo/lock, CI, PLAN, README/docs, and the skill at
  `.opencode/skills/matchalatte-laravel/`.
- In this pass: strengthened the former `PLAN.md` positioning (now in `MASTER_BUILD_SPECIFICATION.md`), added `docs/specification.md` and
  `docs/development-direction.md`, converted the README to English, added the missing
  docs, added the consumer-complete `Cafe` surface (contacts, shift opening, catalogue
  writes, purchase order creation, recipe creation), and added the end-to-end chain test.
- Out of scope: changing lower packages; publishing to crates.io; committing or pushing
  before this pass was verified.

## Sources read

- `MASTER_BUILD_SPECIFICATION.md` (formerly `PLAN.md`), `AGENTS.md`, `Cargo.toml`, `Cargo.lock` (versions), `CHANGELOG.md`,
  `.github/workflows/ci.yml`.
- `src/lib.rs`, `src/provider.rs`, `src/config.rs`, `src/engine/*.rs`,
  `src/engine/operations/*.rs`, `src/engine/operations/stocktake/*.rs`,
  `src/engine/convert/**/*.rs`, `src/structs/**/*.rs`, `src/models/*.rs`.
- `database/migrations/*.rs`, `tests/{cafe,operations,template,chain,common/mod}.rs`.
- Lower package surfaces used at the boundary: `lecibangkok` cashier and coupon
  redeemer fallback, `jeruknipis` outlets and shift model, `salakbali` contacts,
  `sirsakratu` procurement inputs and models, `pisangambon` recipes.

## Coverage ledger

| Area | Covered | Evidence |
| --- | --- | --- |
| Public contract/structs | Yes | `src/structs/**`, `src/lib.rs` |
| Facade and sell composition | Yes | `src/engine/cafe/sell.rs` sell flow and derived keys |
| Orders surface | Yes | `src/engine/orders/` delegating to the cashier |
| Catalogue writes | Yes | `src/engine/catalog.rs` create item/product/variant/price |
| Contacts | Yes | `src/engine/contacts.rs`, classifier in `src/engine/convert/errors/contacts.rs` |
| Outlets open/close shift | Yes | `src/engine/outlets.rs` |
| Procurement PO create/order/receive | Yes | `src/engine/procurement/` |
| Kitchen recipes and batches | Yes | `src/engine/kitchen/`, `src/engine/convert/kitchen.rs` |
| Loyalty expiry | Yes | `src/engine/loyalty.rs` |
| Operations (onboard, day close, stocktake, reconcile) | Yes | `src/engine/operations/**` |
| Reports | Yes | `src/engine/reports/` |
| Errors and mapping | Yes | `src/structs/enums/cafe_error.rs`, `src/engine/convert/errors/*.rs` |
| Config | Yes | `src/config.rs`, `Cafe::with_config` in `src/engine/cafe/mod.rs` |
| Models/migrations | Yes | `src/models/*.rs`, `database/migrations/*.rs` |
| Tests | Yes | `tests/cafe.rs` (9), `tests/operations.rs` (11), `tests/chain.rs` (1), `tests/template.rs` (1) |
| Probes | Yes (local sqlite/fmt/clippy/doc) | probe log |
| Postgres/MySQL runtime | Not run locally | CI jobs cover |

## Evidence table

| Claim | Anchor |
| --- | --- |
| Package/lib/MSRV | `Cargo.toml:1-5`, `Cargo.toml:22-24` |
| Domain deps at 0.1.8 from crates.io | `Cargo.toml:45-54` |
| Public exports | `src/lib.rs:25-37` |
| Provider order in `register` | `src/provider.rs` |
| Sell composition and derived keys | `src/engine/cafe/sell.rs` |
| Error mapping per owner | `src/engine/convert/errors/*.rs` |
| Day-close cash rule | `src/engine/operations/close_day.rs` |
| Stocktake variance posting | `src/engine/operations/stocktake/close.rs` |
| Reconciliation findings | `src/engine/operations/reconcile.rs` |
| Coupon redeemer fallback to the order | the `apply_coupon` file of the lecibangkok cashier (read in its repo) |
| Operational tables and indexes | `database/migrations/2027_01_10_000900_matchalatte_create_operational_tables.rs`, `database/migrations/2027_01_10_001000_matchalatte_create_reconciliation_findings.rs` |

## Drift table

| ID | Status | Detail |
| --- | --- | --- |
| D-001 | resolved | Published to crates.io at 0.2.8; installation uses the registry version. |
| D-002 | open | `sell` is a composition, not one transaction, and is not idempotent as a whole. |
| D-003 | fixed in this pass | `Cafe` had no open-shift surface; `Outlets::open_shift` added. |
| D-004 | resolved | One open stocktake per outlet is enforced by a generated-column unique index. |
| D-005 | open | Config `currency`, tax, service charge, and rounding are stored, not applied to the cashier. |
| D-006 | resolved | Cashier loyalty earning follows `MATCHALATTE_POINTS_PER_100_MINOR`; default `0` keeps it off. |
| D-007 | open | Reconciliation and snapshot periods are labels; reads use `shift_ids`. |
| D-008 | resolved | The crate dispatches its own after-commit events for cross-domain tasks; domain events stay with their owners. |
| D-009 | fixed in this pass | README was an uncommitted Indonesian draft; converted to English. |
| D-010 | fixed in this pass | Missing docs and skill; added. |
| D-011 | fixed in this pass | Missing end-to-end chain test; added as `tests/chain.rs`. |
| D-012 | specified next | Former PLAN section 12.5 examples (`open_orders`, `sales_daily`, `low_stock`) are approved for implementation in `MASTER_BUILD_SPECIFICATION.md` section 8.3 (operator decision 2026-12-16); not yet implemented. |

## Probe log

Run from `/root/project/matchalatte-laravel-rust` on 2026-12-15.

| Probe | Command | Result |
| --- | --- | --- |
| Format | `cargo fmt --all -- --check` | pass |
| Clippy | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | pass (see `/tmp/opencode/matchalatte-gates2.log`) |
| Tests (workspace) | `cargo test --workspace --features sqlite` | pass: cafe 11, operations 11, chain 1, template 1, playground 1, doctests 1 (see log) |
| Chain test alone | `cargo test -p matchalatte-laravel --test chain --features sqlite` | 1 passed |
| Rustdoc | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features` | pass (see log) |
| Anchor/link probe | `bash /tmp/opencode/matchalatte-anchor-probe.sh` | pass |
| Markdown lint | `npx --yes markdownlint-cli2@0.23.2 --no-globs --config /root/project/manifesting/.markdownlint-cli2.yaml <files>` | pass |

## Decision log

- Positioning strengthened in the former `PLAN.md` section 1 (now `MASTER_BUILD_SPECIFICATION.md` sections 1 to 2) and the locked-decisions table:
  core backend engine with full abstraction; the complete coffee shop system is
  built by the consumer on this contract.
- Consumer boundary recorded: every consumer operation goes through the
  `matchalatte` API; missing operations are added to this contract, not worked
  around with lower package imports.
- Closed the consumer-surface gaps found by audit: contacts, shift opening,
  catalogue writes, purchase order creation/order, recipe creation/activation.
- Kept the former `PLAN.md` sections 7.11 and 12.5 as-is in that pass; D-012 is now specified next in `MASTER_BUILD_SPECIFICATION.md` section 8.3.
- Did not run PostgreSQL/MySQL locally (CI covers them); did not publish.

## Delivery report

Target: `matchalatte-laravel` 0.2.8 (`de42b1e`), Rust 1.99, edition 2024, analyzed 2026-12-16.
Docs: `README.md`, `docs/{specification,development-direction,introduction,installation,usage,architecture,errors,compatibility}.md`.
Skill: `.opencode/skills/matchalatte-laravel/` (SKILL.md + api, recipes, errors-and-pitfalls,
internals, compatibility, evidence).
Checks run: fmt, clippy, workspace tests, chain test, rustdoc, anchor probe, markdownlint.
Checks not run: postgres/mysql locally (CI covers), publish dry-run locally (CI job exists).
Target status: branch `docs/package-readme-and-docs`; committed, pushed, and merged via PR after verification.
