//! What an item is used for in the catalogue.

/// What an item is used for in the catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemKind {
    /// A material consumed by recipes or purchases.
    Ingredient,
    /// Something sold to a customer.
    Product,
}
