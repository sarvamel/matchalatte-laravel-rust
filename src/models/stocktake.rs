use laravel::model::model;
use laravel::time::Timestamp;

/// One stocktake session at an outlet.
#[model(table = "matchalatte_stocktakes")]
pub struct Stocktake {
    /// The primary key.
    pub id: i64,
    /// The stable session key.
    pub key: String,
    /// The outlet being counted.
    pub outlet_key: String,
    /// The session state: `open` or `closed`.
    pub status: String,
    /// When the session opened.
    pub opened_at: Timestamp,
    /// When the session closed.
    pub closed_at: Option<Timestamp>,
    /// When the row was created.
    pub created_at: Timestamp,
    /// When the row was last updated.
    pub updated_at: Timestamp,
}
