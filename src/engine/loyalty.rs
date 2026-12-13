//! The loyalty surface: scheduled maintenance driven by the loyalty package.

use markisaungu_laravel::Loyalty as LoyaltyService;

use crate::engine::convert::loyalty_error;
use crate::structs::{CafeResult, ExpiredPointsView};

/// The loyalty use cases at the contract boundary.
#[derive(Clone, Copy, Debug, Default)]
pub struct Loyalty;

impl Loyalty {
    /// A loyalty handle with no state.
    pub fn new() -> Self {
        Self
    }

    /// Expires every point entry whose deadline has passed.
    pub async fn expire(&self) -> CafeResult<ExpiredPointsView> {
        let at: laravel::time::Timestamp = laravel::now().into();

        LoyaltyService::new()
            .expire(at)
            .await
            .map(|expired_entries| ExpiredPointsView { expired_entries })
            .map_err(loyalty_error)
    }
}
