# Introduction

`matchalatte-laravel` is the core backend engine for a coffee shop, with full
abstraction, for [Laravel for Rust](https://crates.io/crates/laravel-rust). One
`Cafe` unifies catalogue, kitchen, stock, purchasing, outlets, loyalty, orders,
and cross-domain operational tasks from twelve cafe packages behind a single
public contract that belongs to this crate.

The contract supports building a complete, functional coffee shop management
system in a consumer application. The consumer adds HTTP, auth, authorization,
UI, scheduling, and queues; this crate owns the domain use cases. The full
positioning, invariants, and known boundaries are in
[Specification](specification.md), and the remaining work before the first
publish is in [Development direction](development-direction.md).

## The model

- `Cafe`: the entry point. It holds the configured cashier and returns one
  sub-service per area: `orders`, `catalog`, `kitchen`, `procurement`,
  `outlets`, `loyalty`, `operations`, and `reports`.
- `Orders`: a thin contract surface over the cashier that owns order state.
  DTOs belong to this crate; transitions (`pay`, `fulfill`, `refund`) are
  executed by the cashier.
- `sell`: the composed sale: open, add lines, confirm, pay, and optionally
  fulfill, in one call.
- Operational domain: day closes, stocktake sessions and lines,
  reconciliations and findings, report snapshots, and onboarding runs. These
  rows store status, period, and aggregates only.
- `CafeError`: the single error enum every use case returns. Lower package
  failures are mapped into it at the boundary.

## Principles

1. One source of truth per domain: stock in the `jambubiji` ledger, discounts
   in the `nanasmuda` coupon engine, order state in `lecibangkok`.
2. One-way dependencies: higher packages know lower ones, never the reverse.
3. Integer money (minor units) and integer base-unit quantities; no floats for
   values that must be accurate.
4. Multi-row operations run in transactions where the owning package provides
   them, and important operations accept idempotency keys.
5. Packages know no HTTP: domain errors carry no status; the consumer maps
   them.

## Example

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

After `laravel migrate`, onboard the first outlet and sell through it. The
worked examples in [Usage](usage.md) cover receiving, production, selling,
refunding, shift closing, day operations, and reporting.

## Where to go next

- [Installation](installation.md) for setup and driver selection.
- [Usage](usage.md) for every `Cafe` use case.
- [Architecture](architecture.md) for the contract tree and placement rules.
- [Errors](errors.md) for the error variants and boundary mapping.
- [Compatibility](compatibility.md) for versions, drivers, and publishing.
