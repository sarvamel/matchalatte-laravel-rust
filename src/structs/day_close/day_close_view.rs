//! One closed business day.

use crate::structs::ids::DayCloseId;

/// One closed business day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayCloseView {
    /// The close identifier.
    pub id: DayCloseId,
    /// The stable close key.
    pub key: String,
    /// The outlet the day belongs to.
    pub outlet_key: String,
    /// The business date, `YYYY-MM-DD`.
    pub business_date: String,
    /// How many orders the day counted.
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
    /// When the day was closed, in RFC 3339.
    pub closed_at: String,
}
