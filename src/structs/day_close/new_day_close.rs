//! The values needed to close one business day.

use crate::structs::ids::ShiftId;

/// The values needed to close one business day.
#[derive(Clone, Debug)]
pub struct NewDayClose {
    /// The stable close key.
    pub key: String,
    /// The outlet the day belongs to.
    pub outlet_key: String,
    /// The business date, `YYYY-MM-DD`.
    pub business_date: String,
    /// The shifts that traded during the day.
    pub shift_ids: Vec<ShiftId>,
    /// The cash counted in the drawer.
    pub counted_cash: i64,
}

impl NewDayClose {
    /// A day close over `shift_ids` with no counted cash yet.
    pub fn new(
        key: impl Into<String>,
        outlet_key: impl Into<String>,
        business_date: impl Into<String>,
        shift_ids: impl IntoIterator<Item = ShiftId>,
    ) -> Self {
        Self {
            key: key.into(),
            outlet_key: outlet_key.into(),
            business_date: business_date.into(),
            shift_ids: shift_ids.into_iter().collect(),
            counted_cash: 0,
        }
    }

    /// Set the cash counted in the drawer.
    pub fn counted_cash(mut self, counted_cash: i64) -> Self {
        self.counted_cash = counted_cash;
        self
    }
}
