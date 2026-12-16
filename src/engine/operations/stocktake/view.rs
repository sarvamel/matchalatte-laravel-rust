//! Stocktake rows and their contract views.

use crate::engine::convert::db_error;
use crate::models::{Stocktake, StocktakeLine};
use crate::structs::{
    CafeResult, ItemId, StocktakeId, StocktakeLineId, StocktakeLineView, StocktakeStatus, StocktakeView,
};

pub(super) async fn stocktake_lines(stocktake_id: i64) -> CafeResult<Vec<StocktakeLine>> {
    StocktakeLine::query()
        .filter(StocktakeLine::stocktake_id.eq(stocktake_id))
        .order_by(StocktakeLine::id)
        .get()
        .await
        .map_err(db_error)
}

pub(super) fn stocktake_view(session: &Stocktake, lines: Vec<StocktakeLine>) -> StocktakeView {
    StocktakeView {
        id: StocktakeId::new(session.id),
        key: session.key.clone(),
        outlet_key: session.outlet_key.clone(),
        status: stocktake_status(&session.status),
        lines: lines
            .into_iter()
            .map(|line| StocktakeLineView {
                id: StocktakeLineId::new(line.id),
                item_id: ItemId::new(line.item_id),
                expected_quantity: line.expected_quantity,
                counted_quantity: line.counted_quantity,
                difference: line.difference,
            })
            .collect(),
    }
}

fn stocktake_status(value: &str) -> StocktakeStatus {
    if value == "closed" {
        StocktakeStatus::Closed
    } else {
        StocktakeStatus::Open
    }
}
