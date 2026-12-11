//! Integration tests for the orchestration crate.

mod common;

use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn every_package_provider_boots_together(_app: Application) {}
