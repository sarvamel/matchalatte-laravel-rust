use crate::structs::enums::StockMode;
use crate::structs::ids::{ItemId, ProductId};

/// A sellable product as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProductView {
    /// The product identifier.
    pub id: ProductId,
    /// The item the product wraps.
    pub item_id: ItemId,
    /// The menu category.
    pub category: String,
    /// How the product's stock is kept.
    pub stock_mode: StockMode,
    /// Whether the product can be sold.
    pub active: bool,
}
