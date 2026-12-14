//! What a contact is used for.

/// What a contact is used for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContactKind {
    /// A customer who buys from the cafe.
    Customer,
    /// A supplier who sells ingredients.
    Supplier,
    /// A staff member.
    Staff,
}

impl ContactKind {
    /// Maps the contact package kind onto the cafe kind.
    pub(crate) fn from_dependency(kind: salakbali_laravel::ContactKind) -> Self {
        match kind {
            salakbali_laravel::ContactKind::Customer => Self::Customer,
            salakbali_laravel::ContactKind::Supplier => Self::Supplier,
            salakbali_laravel::ContactKind::Staff => Self::Staff,
        }
    }

    /// Maps the cafe kind onto the contact package kind.
    pub(crate) fn to_dependency(self) -> salakbali_laravel::ContactKind {
        match self {
            Self::Customer => salakbali_laravel::ContactKind::Customer,
            Self::Supplier => salakbali_laravel::ContactKind::Supplier,
            Self::Staff => salakbali_laravel::ContactKind::Staff,
        }
    }
}
