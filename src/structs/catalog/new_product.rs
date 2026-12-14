use crate::structs::enums::StockMode;
use crate::structs::ids::ItemId;

/// The values needed to create the sellable side of a product item.
#[derive(Clone, Debug)]
pub struct NewProduct {
    /// The product item.
    pub item_id: ItemId,
    /// The menu category.
    pub category: String,
    /// A longer description.
    pub description: Option<String>,
    /// How stock is kept.
    pub stock_mode: StockMode,
    /// Whether tax applies.
    pub taxable: bool,
    /// Whether the service charge applies.
    pub service_chargeable: bool,
    /// Whether the product starts active.
    pub active: bool,
}

impl NewProduct {
    /// A product with tax and service charge enabled.
    pub fn new(item_id: ItemId, category: impl Into<String>, stock_mode: StockMode) -> Self {
        Self {
            item_id,
            category: category.into(),
            description: None,
            stock_mode,
            taxable: true,
            service_chargeable: true,
            active: true,
        }
    }

    /// Set the description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set whether tax applies.
    pub fn taxable(mut self, taxable: bool) -> Self {
        self.taxable = taxable;
        self
    }

    /// Set whether the service charge applies.
    pub fn service_chargeable(mut self, service_chargeable: bool) -> Self {
        self.service_chargeable = service_chargeable;
        self
    }

    /// Set whether the product starts active.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}
