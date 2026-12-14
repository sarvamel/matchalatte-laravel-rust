# Installation

The crate is not published to crates.io at 0.1.0. Until the first publish, use
a path dependency from a sibling checkout.

## In an application

```toml
[dependencies]
matchalatte-laravel = { path = "../matchalatte-laravel-rust", features = ["sqlite"] }
laravel-rust = { version = "0.3.0", features = ["database-sqlite"] }
```

Replace `sqlite` and `database-sqlite` with `postgres`/`database-postgres` or
`mysql`/`database-mysql` for your driver. Register every cafe provider with
one call:

```rust
use laravel::Application;
use matchalatte_laravel::register;

let _app = Application::configure()
    .with_providers(|providers| {
        register(providers);
    })
    .create();
```

`register` adds, in order: `JambubijiServiceProvider`,
`NanasmudaServiceProvider`, `SalakbaliServiceProvider`,
`NanasmaduServiceProvider`, `PisangambonServiceProvider`,
`JeruknipisServiceProvider`, `SirsakratuServiceProvider`,
`MarkisaunguServiceProvider`, `ManggagedongServiceProvider`,
`LecibangkokServiceProvider`, and finally `MatchalatteServiceProvider`.

Run the application's migrations:

```sh
laravel migrate
```

This creates every domain package table plus this crate's seven operational
tables: `matchalatte_day_closes`, `matchalatte_stocktakes`,
`matchalatte_stocktake_lines`, `matchalatte_reconciliations`,
`matchalatte_reconciliation_findings`, `matchalatte_report_snapshots`, and
`matchalatte_onboarding_runs`.

The crate does not select a database driver. The application enables the
driver it uses on its own `laravel-rust` dependency. The crate's `sqlite`,
`postgres`, and `mysql` features exist so the crate can build on its own for
CI, docs.rs, and `cargo publish`; they do not force a driver on an application.

## Requirements

- Rust 1.99 or newer.
- A database. The package tests default to SQLite in memory; PostgreSQL and
  MySQL run in CI through `TEST_DATABASE_URL`.
- A `laravel-rust` version that provides `db::Transaction`, model query
  helpers, and `#[singleton]`. The crate targets `laravel-rust = "0.3"`.

## While developing the package

Use a path dependency from an application:

```toml
[dependencies]
matchalatte-laravel = { path = "../matchalatte-laravel-rust" }
```

To test a local checkout against an application that already depends on the
registry version, use a temporary patch:

```toml
[patch.crates-io]
matchalatte-laravel = { path = "../matchalatte-laravel-rust" }
```

Do not commit the patch unless the application is intentionally tracking the
local checkout.

## Verify

```sh
cargo test -p matchalatte-laravel --all-targets --features sqlite
cargo test -p matchalatte-laravel --doc --features sqlite
cargo run -p playground -- migrate
```
