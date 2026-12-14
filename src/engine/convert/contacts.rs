//! Contact records and their contract view.

use crate::structs::{ContactKind, ContactView};

pub(crate) fn contact_view(contact: salakbali_laravel::Contact) -> ContactView {
    ContactView {
        id: contact.id.into(),
        kind: ContactKind::from_dependency(contact.kind),
        display_name: contact.display_name,
        email: contact.email,
        phone: contact.phone,
        active: contact.active,
    }
}
