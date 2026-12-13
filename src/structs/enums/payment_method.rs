//! How a customer paid.

/// How a customer paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaymentMethod {
    /// Physical cash.
    Cash,
    /// A card terminal.
    Card,
    /// A QR payment.
    Qris,
    /// A bank transfer.
    Transfer,
    /// Anything else.
    Other,
}
