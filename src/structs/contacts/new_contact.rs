use crate::structs::enums::ContactKind;

/// The values needed to create a contact.
#[derive(Clone, Debug)]
pub struct NewContact {
    /// What the contact is used for.
    pub kind: ContactKind,
    /// The name shown in the application.
    pub display_name: String,
    /// The email address.
    pub email: Option<String>,
    /// The phone number.
    pub phone: Option<String>,
    /// The tax or business registration number.
    pub tax_id: Option<String>,
    /// The postal address.
    pub address: Option<String>,
    /// An identifier from an external system.
    pub external_ref: Option<String>,
    /// Whether the contact starts active.
    pub active: bool,
}

impl NewContact {
    /// An active contact with no details yet.
    pub fn new(kind: ContactKind, display_name: impl Into<String>) -> Self {
        Self {
            kind,
            display_name: display_name.into(),
            email: None,
            phone: None,
            tax_id: None,
            address: None,
            external_ref: None,
            active: true,
        }
    }

    /// Set the email address.
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }

    /// Set the phone number.
    pub fn phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(phone.into());
        self
    }

    /// Set the tax or business registration number.
    pub fn tax_id(mut self, tax_id: impl Into<String>) -> Self {
        self.tax_id = Some(tax_id.into());
        self
    }

    /// Set the postal address.
    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = Some(address.into());
        self
    }

    /// Set the external reference.
    pub fn external_ref(mut self, external_ref: impl Into<String>) -> Self {
        self.external_ref = Some(external_ref.into());
        self
    }

    /// Set whether the contact starts active.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}
