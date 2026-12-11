//! Orchestration crate for the cafe backend.
//!
//! [`register`] wires every package provider into one application, and the
//! modules below re-export each package under a functional name. The crate owns
//! no domain tables and no use cases yet.

mod provider;

pub use provider::{KedondongMasamServiceProvider, register};

/// Money, currency, tax, and rounding primitives.
pub mod money {
    pub use dukupalembang_laravel::*;
}

/// Units, dimensions, and conversion factors.
pub mod units {
    pub use sawomatang_laravel::*;
}

/// Contacts and contact kinds.
pub mod contacts {
    pub use salakbali_laravel::*;
}

/// Items, products, variants, modifiers, and prices.
pub mod catalog {
    pub use nanasmadu_laravel::*;
}

/// Recipes, recipe lines, and ingredient requirements.
pub mod recipes {
    pub use pisangambon_laravel::*;
}

/// Kitchen prep batches, fulfillments, and waste.
pub mod kitchen {
    pub use manggagedong_laravel::*;
}

/// Outlets, registers, shifts, and cash counts.
pub mod outlets {
    pub use jeruknipis_laravel::*;
}

/// Purchase orders, receipts, bills, and payments.
pub mod procurement {
    pub use sirsakratu_laravel::*;
}

/// Members, tiers, and loyalty points.
pub mod loyalty {
    pub use markisaungu_laravel::*;
}

/// Orders, order lines, payments, refunds, and discounts.
pub mod orders {
    pub use lecibangkok_laravel::*;
}

/// Low-level quantity ledger from `jambubiji`.
pub mod ledger {
    pub use jambubiji_laravel::*;
}

/// Coupon and discount engine from `nanasmuda`.
pub mod discounts {
    pub use nanasmuda_laravel::*;
}
