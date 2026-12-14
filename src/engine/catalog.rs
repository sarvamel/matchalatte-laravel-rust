//! The catalogue surface: item master writes and lookup at the contract boundary.

use nanasmadu_laravel::{Catalog as CatalogService, ItemId as CatalogItemId};

use crate::engine::convert::{catalog_error, channel, item_view, price_view, product_view, variant_view};
use crate::structs::{
    CafeResult, ItemView, NewItem, NewPrice, NewProduct, NewVariant, PriceView, ProductView, VariantView,
};

/// The catalogue use cases at the contract boundary.
#[derive(Clone, Copy, Debug, Default)]
pub struct Catalog;

impl Catalog {
    /// A catalogue handle with no state.
    pub fn new() -> Self {
        Self
    }

    /// Creates an item in the item master.
    pub async fn create_item(&self, input: NewItem) -> CafeResult<ItemView> {
        let item = nanasmadu_laravel::NewItem {
            key: input.key,
            name: input.name,
            kind: match input.kind {
                crate::structs::ItemKind::Ingredient => nanasmadu_laravel::ItemKind::Ingredient,
                crate::structs::ItemKind::Product => nanasmadu_laravel::ItemKind::Product,
            },
            base_unit: input.base_unit,
            ledger_key: input.ledger_key,
            active: input.active,
        };

        CatalogService::new()
            .create_item(item)
            .await
            .map(item_view)
            .map_err(catalog_error)
    }

    /// Creates the sellable row for a product item.
    pub async fn create_product(&self, input: NewProduct) -> CafeResult<ProductView> {
        let product = nanasmadu_laravel::NewProduct {
            item_id: input.item_id.get(),
            category: input.category,
            description: input.description,
            stock_mode: input.stock_mode.to_dependency(),
            taxable: input.taxable,
            service_chargeable: input.service_chargeable,
            active: input.active,
        };

        CatalogService::new()
            .create_product(product)
            .await
            .map(product_view)
            .map_err(catalog_error)
    }

    /// Adds a variant to a product.
    pub async fn add_variant(&self, input: NewVariant) -> CafeResult<VariantView> {
        let variant = nanasmadu_laravel::NewVariant {
            product_id: input.product_id.get(),
            key: input.key,
            name: input.name,
            sort: input.sort,
            active: input.active,
        };

        CatalogService::new()
            .add_variant(variant)
            .await
            .map(variant_view)
            .map_err(catalog_error)
    }

    /// Stores a price row for a product.
    pub async fn set_price(&self, input: NewPrice) -> CafeResult<PriceView> {
        let price = nanasmadu_laravel::NewPrice {
            product_id: input.product_id.get(),
            variant_id: input.variant_id.map(|id| id.get()),
            outlet_key: input.outlet_key,
            channel: channel(input.channel),
            amount: input.amount,
            currency: input.currency,
            starts_at: input.starts_at,
            ends_at: input.ends_at,
        };

        CatalogService::new()
            .set_price(price)
            .await
            .map(price_view)
            .map_err(catalog_error)
    }

    /// Finds an item, when it exists.
    pub async fn find_item(&self, item_id: crate::structs::ItemId) -> CafeResult<Option<ItemView>> {
        CatalogService::new()
            .find_item_by_id(CatalogItemId::new(item_id.get()))
            .await
            .map(|item| item.map(item_view))
            .map_err(catalog_error)
    }
}
