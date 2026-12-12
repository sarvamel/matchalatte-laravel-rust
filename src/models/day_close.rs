use laravel::model::model;
use laravel::time::Timestamp;

/// One closed business day for an outlet.
#[model(table = "matchalatte_day_closes")]
pub struct DayClose {
    /// The primary key.
    pub id: i64,
    /// The stable close key.
    pub key: String,
    /// The outlet the period belongs to.
    pub outlet_key: String,
    /// The business date, `YYYY-MM-DD`.
    pub business_date: String,
    /// How many orders the period counted.
    pub order_count: i64,
    /// The sum of the counted orders' grand totals.
    pub sales_total: i64,
    /// The sum of the captured payments.
    pub payments_total: i64,
    /// The sum of the paid-out refunds.
    pub refund_total: i64,
    /// The cash the drawer should hold.
    pub expected_cash: i64,
    /// The cash counted at closing.
    pub counted_cash: i64,
    /// The counted cash minus the expected cash.
    pub difference: i64,
    /// The close state.
    pub status: String,
    /// When the day was closed.
    pub closed_at: Timestamp,
    /// When the row was created.
    pub created_at: Timestamp,
    /// When the row was last updated.
    pub updated_at: Timestamp,
}
