//! One kitchen fulfillment written for an order.

use crate::structs::ids::{LineId, RecipeId};

/// One kitchen fulfillment written for an order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FulfillmentLineView {
    /// The fulfillment identifier.
    pub id: i64,
    /// The stable fulfillment key.
    pub key: String,
    /// The order line it fulfills.
    pub order_line_id: LineId,
    /// The recipe version it used.
    pub recipe_id: RecipeId,
    /// How many recipe outputs were consumed.
    pub quantity: i64,
}
