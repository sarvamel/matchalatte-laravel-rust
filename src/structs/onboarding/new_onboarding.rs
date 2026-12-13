//! The values needed to onboard an outlet.

/// The values needed to onboard an outlet.
#[derive(Clone, Debug)]
pub struct NewOnboarding {
    /// The stable run key.
    pub key: String,
    /// The outlet key to create.
    pub outlet_key: String,
    /// The outlet display name.
    pub outlet_name: String,
    /// The outlet IANA timezone.
    pub timezone: String,
    /// The outlet currency.
    pub currency: String,
    /// The first register key.
    pub register_key: String,
    /// The first register name.
    pub register_name: String,
    /// The default tax rate in basis points.
    pub tax_rate_bps: i64,
    /// The default service charge in basis points.
    pub service_charge_bps: i64,
}

impl NewOnboarding {
    /// An outlet with one register named after its key.
    pub fn new(
        key: impl Into<String>,
        outlet_key: impl Into<String>,
        outlet_name: impl Into<String>,
        timezone: impl Into<String>,
        currency: impl Into<String>,
        register_key: impl Into<String>,
    ) -> Self {
        let register_key = register_key.into();

        Self {
            key: key.into(),
            outlet_key: outlet_key.into(),
            outlet_name: outlet_name.into(),
            timezone: timezone.into(),
            currency: currency.into(),
            register_name: register_key.clone(),
            register_key,
            tax_rate_bps: 0,
            service_charge_bps: 0,
        }
    }

    /// Set the first register's display name.
    pub fn register_name(mut self, name: impl Into<String>) -> Self {
        self.register_name = name.into();
        self
    }

    /// Set the default tax rate in basis points.
    pub fn tax_rate_bps(mut self, rate: i64) -> Self {
        self.tax_rate_bps = rate;
        self
    }

    /// Set the default service charge in basis points.
    pub fn service_charge_bps(mut self, rate: i64) -> Self {
        self.service_charge_bps = rate;
        self
    }
}
