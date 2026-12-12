//! The `Cafe` facade: one entry point for the backend's cross-package use cases.

use laravel::config::Section;
use laravel::container::singleton;

use jeruknipis_laravel::{Outlets, ShiftSummary};
use lecibangkok_laravel::{
    Cashier, CashierConfig, FulfillmentResult, NewOrder, Order, OrderStatus, Payment, ReservationMode,
};
use manggagedong_laravel::{BatchResult, Kitchen, NewBatch};
use sirsakratu_laravel::{NewReceipt, Procurement, ReceiptResult};

use crate::config::MatchaLatteConfig;
use crate::error::{CafeError, CafeResult};

/// Runs the use cases that span more than one package.
///
/// `Cafe` owns no state beyond a configured [`Cashier`]; each method delegates
/// to the package that owns the operation and keeps its transaction.
#[derive(Clone, Debug)]
pub struct Cafe {
    cashier: Cashier,
    config: MatchaLatteConfig,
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
            config: MatchaLatteConfig::default(),
        }
    }

    /// A cafe configured from `config`.
    ///
    /// `reservation_mode` accepts `none` or `claim`; any other value is
    /// rejected. `order_hold_minutes` is clamped to a day and converted to the
    /// cashier's hold in seconds.
    pub fn with_config(config: MatchaLatteConfig) -> CafeResult<Self> {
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
    pub fn config(&self) -> &MatchaLatteConfig {
        &self.config
    }

    /// The cashier behind the order use cases.
    pub fn cashier(&self) -> Cashier {
        self.cashier
    }

    /// Opens a draft order.
    pub async fn open_order(&self, input: NewOrder) -> CafeResult<Order> {
        Ok(self.cashier.open(input).await?)
    }

    /// Confirms an order when needed, takes `payment`, and returns the order.
    ///
    /// An order that is already paid, fulfilled, or refunded is returned
    /// unchanged, so a retried checkout is safe. The confirmation uses a key
    /// derived from the order, and the payment keeps its own idempotency key or
    /// gets one derived from the order and amount.
    pub async fn checkout(&self, order_id: i64, payment: Payment) -> CafeResult<Order> {
        let current = self.order(order_id).await?;

        if matches!(
            current.status,
            OrderStatus::Paid | OrderStatus::Fulfilled | OrderStatus::PartiallyRefunded | OrderStatus::Refunded
        ) {
            return Ok(current);
        }

        if current.status == OrderStatus::Draft {
            let key = format!("matchalatte:order:{order_id}:confirm");
            self.cashier.confirm(order_id, &key).await?;
        }

        let key = payment
            .idempotency_key
            .clone()
            .unwrap_or_else(|| format!("matchalatte:order:{order_id}:pay:{}", payment.amount));
        self.cashier.pay(order_id, payment.idempotency_key(key)).await?;

        self.order(order_id).await
    }

    /// Fulfills a paid order and returns its kitchen fulfillments.
    pub async fn fulfill(&self, order_id: i64, idempotency_key: &str) -> CafeResult<FulfillmentResult> {
        Ok(self.cashier.fulfill(order_id, idempotency_key).await?)
    }

    /// Receives a delivery and posts it to the stock ledger.
    pub async fn receive_stock(&self, input: NewReceipt) -> CafeResult<ReceiptResult> {
        Ok(Procurement::new().receive(input).await?)
    }

    /// Plans, starts, and completes a prep batch in one call.
    ///
    /// The completion key is derived from the batch key, so repeating a
    /// completed batch returns the stored result. A batch key that is already
    /// planned fails at the planning step.
    pub async fn produce(&self, input: NewBatch) -> CafeResult<BatchResult> {
        let kitchen = Kitchen::new();
        let batch = kitchen.plan(input).await?;
        kitchen.start(batch.id).await?;

        let key = format!("matchalatte:batch:{}:complete", batch.key);

        Ok(kitchen.complete(batch.id, &key).await?)
    }

    /// Closes a shift and returns its cash summary.
    pub async fn close_shift(&self, shift_id: i64, counted_cash: i64) -> CafeResult<ShiftSummary> {
        Ok(Outlets::new().close_shift(shift_id, counted_cash).await?)
    }

    async fn order(&self, order_id: i64) -> CafeResult<Order> {
        self.cashier
            .find_order(order_id)
            .await?
            .ok_or_else(|| CafeError::Orders(lecibangkok_laravel::LeciError::OrderNotFound(order_id)))
    }
}

#[singleton]
async fn cafe(config: Section<MatchaLatteConfig>) -> laravel::Result<Cafe> {
    match Cafe::with_config((*config).clone()) {
        Ok(cafe) => Ok(cafe),
        Err(error) => Err(laravel::Error::msg(error.to_string())),
    }
}
