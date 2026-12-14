use laravel::time::Timestamp;

use crate::structs::enums::Channel;
use crate::structs::ids::{ProductId, VariantId};

/// The values needed to set a price.
#[derive(Clone, Debug)]
pub struct NewPrice {
    /// The product the price applies to.
    pub product_id: ProductId,
    /// A specific variant, or `None` for every variant.
    pub variant_id: Option<VariantId>,
    /// A specific outlet, or `None` for every outlet.
    pub outlet_key: Option<String>,
    /// The sales channel.
    pub channel: Channel,
    /// The amount in minor units.
    pub amount: i64,
    /// The currency code.
    pub currency: String,
    /// When the price becomes valid.
    pub starts_at: Option<Timestamp>,
    /// When the price stops being valid.
    pub ends_at: Option<Timestamp>,
}

impl NewPrice {
    /// A price with no variant, no outlet restriction, and no window.
    pub fn new(product_id: ProductId, channel: Channel, amount: i64, currency: impl Into<String>) -> Self {
        Self {
            product_id,
            variant_id: None,
            outlet_key: None,
            channel,
            amount,
            currency: currency.into(),
            starts_at: None,
            ends_at: None,
        }
    }

    /// Restrict the price to a variant.
    pub fn variant(mut self, variant_id: VariantId) -> Self {
        self.variant_id = Some(variant_id);
        self
    }

    /// Restrict the price to an outlet.
    pub fn outlet(mut self, outlet_key: impl Into<String>) -> Self {
        self.outlet_key = Some(outlet_key.into());
        self
    }

    /// Set the validity window.
    pub fn window(mut self, starts_at: impl Into<Timestamp>, ends_at: Option<Timestamp>) -> Self {
        self.starts_at = Some(starts_at.into());
        self.ends_at = ends_at;
        self
    }
}
