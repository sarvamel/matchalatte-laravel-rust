//! The state of a purchase order.

/// The state of a purchase order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PurchaseOrderStatus {
    /// Created but not sent to the supplier.
    Draft,
    /// Sent to the supplier.
    Ordered,
    /// Some lines arrived.
    Partial,
    /// Every line arrived.
    Received,
    /// Cancelled before completion.
    Cancelled,
}

impl PurchaseOrderStatus {
    /// Maps the procurement package purchase order state onto the cafe state.
    pub(crate) fn from_dependency(status: sirsakratu_laravel::PurchaseOrderStatus) -> Self {
        match status {
            sirsakratu_laravel::PurchaseOrderStatus::Draft => Self::Draft,
            sirsakratu_laravel::PurchaseOrderStatus::Ordered => Self::Ordered,
            sirsakratu_laravel::PurchaseOrderStatus::Partial => Self::Partial,
            sirsakratu_laravel::PurchaseOrderStatus::Received => Self::Received,
            sirsakratu_laravel::PurchaseOrderStatus::Cancelled => Self::Cancelled,
        }
    }
}
