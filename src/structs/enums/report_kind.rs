//! A report that can be snapshotted.

/// A report that can be snapshotted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReportKind {
    /// Order and payment totals.
    Sales,
}

impl ReportKind {
    /// The name stored in the `report` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sales => "sales",
        }
    }
}
