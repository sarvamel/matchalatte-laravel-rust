//! The `Cafe` facade: sub-services per area plus composed cross-domain sales.

use laravel::config::Section;
use laravel::container::singleton;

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
use crate::structs::{CafeError, CafeResult, NewLine, OrderView, SaleInput, SaleResult};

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
    /// cashier's hold in seconds.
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

        let cashier = Cashier::with_config(CashierConfig {
            reservation_mode,
            hold_seconds: config.order_hold_minutes.clamp(0, 24 * 60) * 60,
            points_per_100_minor: 0,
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

    /// Opens, pays, and optionally fulfills an order.
    ///
    /// Each step calls [`Orders`], which calls the cashier. `Cafe` writes no
    /// order state itself.
    pub async fn sell(&self, input: SaleInput) -> CafeResult<SaleResult> {
        let orders = self.orders();
        let opened = orders.open(input.order).await?;

        for line in input.lines {
            let mut new_line = NewLine::new(line.item_id, line.quantity);
            new_line.variant_id = line.variant_id;

            orders.add_line(opened.id, new_line).await?;
        }

        let confirm_key = format!("matchalatte:order:{}:confirm", opened.id.get());
        orders.confirm(opened.id, &confirm_key).await?;

        let payment = orders.pay(opened.id, input.payment).await?;
        let mut order: OrderView = orders.get(opened.id).await?;

        let fulfillment = if input.fulfill {
            let fulfill_key = format!("matchalatte:order:{}:fulfill", opened.id.get());
            let fulfilled = orders.fulfill(opened.id, &fulfill_key).await?;
            order = fulfilled.order.clone();
            Some(fulfilled)
        } else {
            None
        };

        Ok(SaleResult {
            order,
            payments: vec![payment],
            fulfillment,
        })
    }
}

#[singleton]
async fn cafe(config: Section<MatchalatteConfig>) -> laravel::Result<Cafe> {
    match Cafe::with_config((*config).clone()) {
        Ok(cafe) => Ok(cafe),
        Err(error) => Err(laravel::Error::msg(error.to_string())),
    }
}
