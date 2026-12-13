//! The catalogue surface: item lookup at the contract boundary.

use nanasmadu_laravel::{Catalog as CatalogService, ItemId as CatalogItemId};

use crate::engine::convert::{catalog_error, item_view};
use crate::structs::{CafeResult, ItemId, ItemView};

/// The catalogue use cases at the contract boundary.
#[derive(Clone, Copy, Debug, Default)]
pub struct Catalog;

impl Catalog {
    /// A catalogue handle with no state.
    pub fn new() -> Self {
        Self
    }

    /// Finds an item, when it exists.
    pub async fn find_item(&self, item_id: ItemId) -> CafeResult<Option<ItemView>> {
        CatalogService::new()
            .find_item_by_id(CatalogItemId::new(item_id.get()))
            .await
            .map(|item| item.map(item_view))
            .map_err(catalog_error)
    }
}
