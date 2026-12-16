# Contributing

## Setup

```sh
just db-up      # optional, for PostgreSQL and MySQL tests
RUST_MIN_STACK=16777216 cargo test --workspace --features sqlite
```

## Checks

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
RUST_MIN_STACK=16777216 cargo test --workspace --features sqlite
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
```
