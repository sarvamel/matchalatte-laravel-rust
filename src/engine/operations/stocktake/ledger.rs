//! Ledger lookups shared by the stocktake steps.

use jambubiji_laravel::Ledger;
use nanasmadu_laravel::{Catalog, ItemId as CatalogItemId};

use crate::engine::convert::{catalog_error, ledger_error};
use crate::structs::{CafeError, CafeResult, ItemId, StocktakeCount};

pub(super) async fn expected_quantity(count: &StocktakeCount, location: &str) -> CafeResult<i64> {
    if count.counted_quantity < 0 {
        return Err(CafeError::InvalidInput {
            field: "counted_quantity",
            message: format!("item {} was counted below zero", count.item_id.get()),
        });
    }

    let ledger_key = ledger_key(count.item_id).await?;

    let balance = Ledger::new()
        .balance(&ledger_key, location)
        .await
        .map_err(ledger_error)?;

    Ok(balance.map_or(0, |balance| balance.quantity))
}

pub(super) async fn ledger_key(item_id: ItemId) -> CafeResult<String> {
    let item = Catalog::new()
        .find_item_by_id(CatalogItemId::new(item_id.get()))
        .await
        .map_err(catalog_error)?
        .ok_or(CafeError::NotFound {
            entity: "item",
            id: item_id.get(),
        })?;

    item.ledger_key.ok_or(CafeError::Unavailable {
        message: format!("item {} holds no stock", item_id.get()),
    })
}
