//! The contact surface: staff, supplier, and customer contacts at the contract boundary.

use salakbali_laravel::{Contacts as ContactService, NewContact as ContactInput};

use crate::engine::convert::{contact_view, contacts_error};
use crate::structs::{CafeResult, ContactId, ContactView, NewContact};

/// The contact use cases at the contract boundary.
#[derive(Clone, Copy, Debug, Default)]
pub struct Contacts;

impl Contacts {
    /// A contact handle with no state.
    pub fn new() -> Self {
        Self
    }

    /// Creates a contact.
    pub async fn create(&self, input: NewContact) -> CafeResult<ContactView> {
        let contact = ContactInput {
            kind: input.kind.to_dependency(),
            display_name: input.display_name,
            email: input.email,
            phone: input.phone,
            tax_id: input.tax_id,
            address: input.address,
            external_ref: input.external_ref,
            active: input.active,
        };

        ContactService::new()
            .create(contact)
            .await
            .map(contact_view)
            .map_err(contacts_error)
    }

    /// Finds a contact, when it exists.
    pub async fn find(&self, contact_id: ContactId) -> CafeResult<Option<ContactView>> {
        ContactService::new()
            .find(contact_id.get())
            .await
            .map(|contact| contact.map(contact_view))
            .map_err(contacts_error)
    }
}
