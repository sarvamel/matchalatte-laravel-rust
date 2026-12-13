//! Where an order is served.

/// Where an order is served.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Channel {
    /// Eaten in the outlet.
    DineIn,
    /// Taken away.
    Takeaway,
    /// Delivered.
    Delivery,
}
