//! An item as the contract presents it.

use super::enums::ItemKind;
use super::ids::ItemId;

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
