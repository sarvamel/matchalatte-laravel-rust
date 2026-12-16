//! Typed identifiers owned by the cafe public contract.

macro_rules! id_type {
    ($(#[$outer:meta])* $name:ident) => {
        $(#[$outer])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(i64);

        impl $name {
            /// Wraps a stored identifier.
            pub const fn new(value: i64) -> Self {
                Self(value)
            }

            /// Returns the stored value.
            pub const fn get(self) -> i64 {
                self.0
            }
        }

        impl From<$name> for i64 {
            fn from(id: $name) -> Self {
                id.get()
            }
        }

        impl From<i64> for $name {
            fn from(value: i64) -> Self {
                Self::new(value)
            }
        }
    };
}

id_type!(
    /// An order identifier.
    OrderId
);
id_type!(
    /// An order line identifier.
    LineId
);
id_type!(
    /// A payment identifier.
    PaymentId
);
id_type!(
    /// A refund identifier.
    RefundId
);
id_type!(
    /// An outlet identifier.
    OutletId
);
id_type!(
    /// A register identifier.
    RegisterId
);
id_type!(
    /// A shift identifier.
    ShiftId
);
id_type!(
    /// A catalogue item identifier.
    ItemId
);
id_type!(
    /// A catalogue variant identifier.
    VariantId
);
id_type!(
    /// A catalogue modifier identifier.
    ModifierId
);
id_type!(
    /// A recipe version identifier.
    RecipeId
);
id_type!(
    /// A production batch identifier.
    BatchId
);
id_type!(
    /// A loyalty member identifier.
    MemberId
);
id_type!(
    /// A contact identifier.
    ContactId
);

id_type!(
    /// A catalogue product identifier.
    ProductId
);
id_type!(
    /// A catalogue price identifier.
    PriceId
);
id_type!(
    /// A purchase order identifier.
    PurchaseOrderId
);
id_type!(
    /// A purchase order line identifier.
    PurchaseOrderLineId
);
id_type!(
    /// A day close identifier.
    DayCloseId
);
id_type!(
    /// A stocktake session identifier.
    StocktakeId
);
id_type!(
    /// A stocktake line identifier.
    StocktakeLineId
);
id_type!(
    /// A reconciliation run identifier.
    ReconciliationId
);
id_type!(
    /// A report snapshot identifier.
    ReportSnapshotId
);
id_type!(
    /// An onboarding run identifier.
    OnboardingRunId
);
