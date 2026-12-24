use laravel::config::Section;

/// Configuration for the cafe backend, read from `MATCHALATTE_*` environment
/// variables.
#[derive(Clone, Debug, Section)]
pub struct MatchalatteConfig {
    /// The currency the backend uses when a caller leaves one out.
    #[env("MATCHALATTE_CURRENCY", default = "IDR")]
    pub currency: String,
    /// The tax rate in basis points that outlets are configured with.
    #[env("MATCHALATTE_TAX_RATE_BPS", default = 1100)]
    pub tax_rate_bps: i64,
    /// The service charge in basis points that outlets are configured with.
    #[env("MATCHALATTE_SERVICE_CHARGE_BPS", default = 0)]
    pub service_charge_bps: i64,
    /// The rounding rule name that outlets are configured with.
    #[env("MATCHALATTE_ROUNDING", default = "half_up")]
    pub rounding: String,
    /// Whether confirming an order claims stock: `none` or `claim`.
    #[env("MATCHALATTE_RESERVATION_MODE", default = "none")]
    pub reservation_mode: String,
    /// How long a claim stays open, in minutes.
    #[env("MATCHALATTE_ORDER_HOLD_MINUTES", default = 15)]
    pub order_hold_minutes: i64,
    /// Loyalty points awarded per 100 minor units paid; `0` disables earning.
    #[env("MATCHALATTE_POINTS_PER_100_MINOR", default = 0)]
    pub points_per_100_minor: i64,
}
