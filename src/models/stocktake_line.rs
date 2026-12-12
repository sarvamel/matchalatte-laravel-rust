use laravel::model::model;
use laravel::time::Timestamp;

/// One counted item in a stocktake session.
#[model(table = "matchalatte_stocktake_lines")]
pub struct StocktakeLine {
    /// The primary key.
    pub id: i64,
    /// The session that owns the line.
    pub stocktake_id: i64,
    /// The counted catalogue item.
    pub item_id: i64,
    /// The quantity the ledger reported when the session opened.
    pub expected_quantity: i64,
    /// The quantity a person counted.
    pub counted_quantity: i64,
    /// The counted quantity minus the expected quantity.
    pub difference: i64,
    /// When the row was created.
    pub created_at: Timestamp,
    /// When the row was last updated.
    pub updated_at: Timestamp,
}
