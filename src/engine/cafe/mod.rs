//! The `Cafe` facade: sub-services per area plus composed cross-domain sales.

use lecibangkok_laravel::{Cashier, CashierConfig, ReservationMode};

use crate::config::MatchalatteConfig;
use crate::engine::catalog::Catalog;
use crate::engine::contacts::Contacts;
use crate::engine::kitchen::Kitchen;
use crate::engine::loyalty::Loyalty;
use crate::engine::operations::Operations;
use crate::engine::orders::Orders;
use crate::engine::outlets::Outlets;
use crate::engine::procurement::Procurement;
use crate::engine::reports::Reports;
use crate::structs::{CafeError, CafeResult};

mod sell;

/// The cafe backend.
///
/// `Cafe` holds the configured cashier and returns one sub-service per area. It
/// owns no order transition: every step calls the package that owns the state.
#[derive(Clone, Debug)]
pub struct Cafe {
    cashier: Cashier,
    config: MatchalatteConfig,
}

impl Default for Cafe {
    fn default() -> Self {
        Self::new()
    }
}

impl Cafe {
    /// A cafe with the default configuration.
    pub fn new() -> Self {
        Self {
            cashier: Cashier::new(),
            config: MatchalatteConfig::default(),
        }
    }

    /// A cafe configured from `config`.
    ///
    /// `reservation_mode` accepts `none` or `claim`; any other value is
    /// rejected. `order_hold_minutes` is clamped to a day and converted to the
    /// cashier's hold in seconds. `points_per_100_minor` must not be negative;
    /// `0` disables loyalty earning.
    pub fn with_config(config: MatchalatteConfig) -> CafeResult<Self> {
        let reservation_mode = match config.reservation_mode.trim().to_ascii_lowercase().as_str() {
            "none" => ReservationMode::None,
            "claim" => ReservationMode::Claim,
            value => {
                return Err(CafeError::InvalidConfig {
                    name: "reservation_mode",
                    value: value.to_owned(),
                });
            }
        };

        if config.points_per_100_minor < 0 {
            return Err(CafeError::InvalidConfig {
                name: "points_per_100_minor",
                value: config.points_per_100_minor.to_string(),
            });
        }

        let cashier = Cashier::with_config(CashierConfig {
            reservation_mode,
            hold_seconds: config.order_hold_minutes.clamp(0, 24 * 60) * 60,
            points_per_100_minor: config.points_per_100_minor,
        });

        Ok(Self { cashier, config })
    }

    /// The configuration the cafe was built with.
    pub fn config(&self) -> &MatchalatteConfig {
        &self.config
    }

    /// The order use cases.
    pub fn orders(&self) -> Orders {
        Orders::new(self.cashier)
    }

    /// The catalogue use cases.
    pub fn catalog(&self) -> Catalog {
        Catalog::new()
    }

    /// The contact use cases.
    pub fn contacts(&self) -> Contacts {
        Contacts::new()
    }

    /// The kitchen use cases.
    pub fn kitchen(&self) -> Kitchen {
        Kitchen::new()
    }

    /// The procurement use cases.
    pub fn procurement(&self) -> Procurement {
        Procurement::new()
    }

    /// The outlet use cases.
    pub fn outlets(&self) -> Outlets {
        Outlets::new()
    }

    /// The loyalty use cases.
    pub fn loyalty(&self) -> Loyalty {
        Loyalty::new()
    }

    /// The cross-domain operational tasks.
    pub fn operations(&self) -> Operations {
        Operations::new(self.cashier)
    }

    /// The reporting read models.
    pub fn reports(&self) -> Reports {
        Reports::new(self.orders())
    }
}
