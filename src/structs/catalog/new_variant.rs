use crate::structs::ids::ProductId;

/// The values needed to add a variant.
#[derive(Clone, Debug)]
pub struct NewVariant {
    /// The product the variant belongs to.
    pub product_id: ProductId,
    /// The key, unique within the product.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The menu order.
    pub sort: i64,
    /// Whether the variant starts active.
    pub active: bool,
}

impl NewVariant {
    /// A variant with sort `0`.
    pub fn new(product_id: ProductId, key: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            product_id,
            key: key.into(),
            name: name.into(),
            sort: 0,
            active: true,
        }
    }

    /// Set the menu order.
    pub fn sort(mut self, sort: i64) -> Self {
        self.sort = sort;
        self
    }

    /// Set whether the variant starts active.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}
