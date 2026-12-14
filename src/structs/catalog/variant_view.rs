use crate::structs::ids::{ProductId, VariantId};

/// A product variant as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantView {
    /// The variant identifier.
    pub id: VariantId,
    /// The product the variant belongs to.
    pub product_id: ProductId,
    /// The stable key.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The menu order.
    pub sort: i64,
    /// Whether the variant can be sold.
    pub active: bool,
}
