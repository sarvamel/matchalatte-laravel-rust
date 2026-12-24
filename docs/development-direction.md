# Development direction

Where `matchalatte-laravel` goes next, in the order the specification requires. The design
authority is `MASTER_BUILD_SPECIFICATION.md` (roadmap phases in Appendix C.4, definition
of done in section 16); this page turns those phases into the remaining work for this crate.

## Position today

Phase 6 (composition and public contract) is implemented: provider registration,
the `Cafe` facade with sub-services, the composed `sell` flow, and the
operational domain (onboarding, day close, stocktake, reconciliation, report
snapshots) all exist and are covered by integration tests. The crate was
published at 0.2.8 on 2026-12-15; contract hardening and the Phase 7 gates
continue after publishing.

## Phase 6 completion

1. **One end-to-end chain test.** Prove the whole business day in a single test:
   receive stock against a purchase order, produce a batch from a recipe, sell,
   refund, and close the shift (`tests/chain.rs`). The individual steps are
   already tested in `tests/cafe.rs`; the chain test closes the definition of
   done in `MASTER_BUILD_SPECIFICATION.md` section 16.
2. **Contract test.** A consumer-only surface check: a test that imports only
   `matchalatte_laravel` and drives the full chain, proving no lower package
   type is needed (MASTER_BUILD_SPECIFICATION.md Appendix C.3, former PLAN section 14.2).

## Documentation

1. English user docs: introduction, installation, usage, errors, compatibility,
   building on `docs/architecture.md` and `docs/specification.md`.
2. A package usage skill under `.opencode/skills/matchalatte-laravel/` with API,
   recipes, error, internals, compatibility, and evidence references.
3. `MASTER_BUILD_SPECIFICATION.md` corrections only where a decision in this repository supersedes the
   specification text, recorded in the same change (AGENTS.md section 7).

## Phase 7 hardening

1. **Real databases.** The PostgreSQL and MySQL CI jobs already exist; every
   gate must be green there before publishing, not only on SQLite.
2. **Concurrency probes.** Parallel stocktake opens and day closes against
   PostgreSQL, where row locks and constraints behave differently from SQLite.
3. **Simple load check.** A repeatable smoke load over the sell path to catch
   accidental quadratic reads (shift reads are already deduplicated per run).
4. **Boundary security review.** Confirm no public signature leaks a lower
   package type, module, or error, and that error mapping at the boundary does
   not expose internal messages beyond the mapped variant.

## Publishing

Publish order is topological (MASTER_BUILD_SPECIFICATION.md section 15) with `matchalatte-laravel`
last; the 0.2.8 publish followed this order. Prerequisites for every release:
every lower crate available on crates.io, `cargo publish --dry-run` green,
README/LICENSE/CHANGELOG present, and no path dependencies in the published
manifest. Publishing, tagging, and GitHub releases wait for explicit operator
approval (AGENTS.md section 6).

## After publishing

The consumer application is a separate project. It adds HTTP, auth, roles, UI,
schedule, and queues on top of the `Cafe` contract (MASTER_BUILD_SPECIFICATION.md section 2). Decisions
that belong to that project (first consumer transport, printing, offline mode)
are not taken in this repository.

## Decision backlog

| # | Question | Status |
| --- | --- | --- |
| 1 | Plan section 12.5 names `open_orders`, `sales_daily`, and `low_stock`; are they wanted additions or stale text? | Open; current API in section 7.11 is authoritative until decided |
| 2 | Loyalty earning through the cashier is `points_per_100_minor: 0`; add a config key? | Done: `MATCHALATTE_POINTS_PER_100_MINOR` applies the rate; negative values are rejected |
| 3 | Config fields `currency`, tax, service charge, and rounding are stored but not applied to the cashier | Documented boundary in the current contract |
| 4 | `onboard_outlet` seeds no catalogue or recipes | Documented boundary in the current contract |
| 5 | `sell` is not atomic or idempotent as a whole | Documented; manual steps with payment keys are the retry-safe path |
| 6 | One open stocktake per outlet is query-checked, not unique-indexed | Done: generated-column unique index enforces it in the database |
| 7 | Reconciliation and snapshot periods are labels; reads use `shift_ids` | Documented per MASTER_BUILD_SPECIFICATION.md Appendix C.1 (former PLAN section 7.11); functional period reads specified next in section 8.3 |
| 8 | Own events for cross-domain tasks | Done: `DayClosed`, `StocktakeClosed`, `ReconciliationCompleted`, `ReportSnapshotWritten`, and `OnboardingCompleted` dispatch after commit (section 8.4) |
| 9 | No `open_shift` surface on `Cafe` | Done: `open_shift`, contacts, catalogue writes, purchase order creation, and recipe creation are on the `Cafe` surface; the end-to-end chain test drives everything through `matchalatte` |
| 10 | First publish timing | Done: published at 0.2.8 on 2026-12-15; future releases wait for operator approval |
| 11 | Consumer must not import lower packages for any operation | Done for consumer operations: the full `Cafe` surface needs only `matchalatte` types (row 9) |
