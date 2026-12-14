use crate::structs::enums::Channel;
use crate::structs::ids::{PriceId, ProductId, VariantId};

/// A price row as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriceView {
    /// The price identifier.
    pub id: PriceId,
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
}
