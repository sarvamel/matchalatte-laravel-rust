//! How a product's stock is kept.

/// How a product's stock is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StockMode {
    /// Made to order from a recipe; it has no balance of its own.
    Prepared,
    /// Sold from stock and therefore has a ledger key.
    Stocked,
    /// Not stocked, such as a service or a delivery fee.
    Service,
}

impl StockMode {
    /// Maps the catalogue package stock mode onto the cafe stock mode.
    pub(crate) fn from_dependency(mode: nanasmadu_laravel::StockMode) -> Self {
        match mode {
            nanasmadu_laravel::StockMode::Prepared => Self::Prepared,
            nanasmadu_laravel::StockMode::Stocked => Self::Stocked,
            nanasmadu_laravel::StockMode::Service => Self::Service,
        }
    }

    /// Maps the cafe stock mode onto the catalogue package stock mode.
    pub(crate) fn to_dependency(self) -> nanasmadu_laravel::StockMode {
        match self {
            Self::Prepared => nanasmadu_laravel::StockMode::Prepared,
            Self::Stocked => nanasmadu_laravel::StockMode::Stocked,
            Self::Service => nanasmadu_laravel::StockMode::Service,
        }
    }
}
