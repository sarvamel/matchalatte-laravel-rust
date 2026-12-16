//! The procurement surface: stock receiving driven by the purchasing package.

mod draft;
mod receiving;

/// The procurement use cases at the contract boundary.
#[derive(Clone, Copy, Debug, Default)]
pub struct Procurement;

impl Procurement {
    /// A procurement handle with no state.
    pub fn new() -> Self {
        Self
    }
}
