//! The kitchen surface: production batches driven by the kitchen package.

mod batch;
mod recipe;

/// The kitchen use cases at the contract boundary.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kitchen;

impl Kitchen {
    /// A kitchen handle with no state.
    pub fn new() -> Self {
        Self
    }
}
