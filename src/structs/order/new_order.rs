//! The values needed to open an order.

use crate::structs::enums::Channel;
use crate::structs::ids::{ContactId, MemberId, OutletId, RegisterId, ShiftId};

/// The values needed to open an order.
#[derive(Clone, Debug)]
pub struct NewOrder {
    /// The outlet that sells the order.
    pub outlet_id: OutletId,
    /// The register that opens it.
    pub register_id: RegisterId,
    /// The shift that owns it.
    pub shift_id: ShiftId,
    /// Where it is served.
    pub channel: Channel,
    /// The three-letter currency code.
    pub currency: String,
    /// The customer contact, when known.
    pub customer_contact_id: Option<ContactId>,
    /// The loyalty member, when enrolled.
    pub member_id: Option<MemberId>,
    /// Free-form notes.
    pub notes: Option<String>,
}

impl NewOrder {
    /// A draft order at an outlet, register, and shift.
    pub fn new(
        outlet_id: OutletId,
        register_id: RegisterId,
        shift_id: ShiftId,
        channel: Channel,
        currency: impl Into<String>,
    ) -> Self {
        Self {
            outlet_id,
            register_id,
            shift_id,
            channel,
            currency: currency.into(),
            customer_contact_id: None,
            member_id: None,
            notes: None,
        }
    }

    /// Attach the customer contact.
    pub fn customer(mut self, contact_id: ContactId) -> Self {
        self.customer_contact_id = Some(contact_id);
        self
    }

    /// Attach the loyalty member.
    pub fn member(mut self, member_id: MemberId) -> Self {
        self.member_id = Some(member_id);
        self
    }

    /// Attach free-form notes.
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }
}
