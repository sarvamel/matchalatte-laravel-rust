use crate::structs::ids::{ContactId, OutletId, RegisterId};

/// The values needed to open a shift.
#[derive(Clone, Debug)]
pub struct NewShift {
    /// The stable shift key.
    pub key: String,
    /// The outlet that owns the shift.
    pub outlet_id: OutletId,
    /// The register the shift runs on.
    pub register_id: RegisterId,
    /// The staff contact who runs the shift.
    pub staff_contact_id: ContactId,
    /// The cash present when the shift opens.
    pub opening_float: i64,
}

impl NewShift {
    /// A shift opening with the given float.
    pub fn new(
        key: impl Into<String>,
        outlet_id: OutletId,
        register_id: RegisterId,
        staff_contact_id: ContactId,
        opening_float: i64,
    ) -> Self {
        Self {
            key: key.into(),
            outlet_id,
            register_id,
            staff_contact_id,
            opening_float,
        }
    }
}
