//! Catalogue types owned by the cafe contract.

use super::ids::ItemId;

/// What an item is used for in the catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemKind {
    /// A material consumed by recipes or purchases.
    Ingredient,
    /// Something sold to a customer.
    Product,
}

/// An item as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemView {
    /// The item identifier.
    pub id: ItemId,
    /// The stable item key.
    pub key: String,
    /// The display name.
    pub name: String,
    /// Whether the item is an ingredient or a product.
    pub kind: ItemKind,
    /// The standard base unit code.
    pub base_unit: String,
    /// Whether the item can be used in new documents.
    pub active: bool,
}
