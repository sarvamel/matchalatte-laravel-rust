use crate::structs::enums::ShiftStatus;
use crate::structs::ids::{ContactId, OutletId, RegisterId, ShiftId};

/// An open shift as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShiftView {
    /// The shift identifier.
    pub id: ShiftId,
    /// The stable shift key.
    pub key: String,
    /// The outlet that owns the shift.
    pub outlet_id: OutletId,
    /// The register the shift runs on.
    pub register_id: RegisterId,
    /// The staff contact who runs the shift.
    pub staff_contact_id: ContactId,
    /// The current state of the shift.
    pub status: ShiftStatus,
    /// The cash present when the shift opened.
    pub opening_float: i64,
    /// The cash expected from the float and movements.
    pub expected_cash: i64,
}
