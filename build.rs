//! Rebuilds the crate when embedded migrations change.

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
}
