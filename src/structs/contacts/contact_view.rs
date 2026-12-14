use crate::structs::enums::ContactKind;
use crate::structs::ids::ContactId;

/// A contact as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContactView {
    /// The contact identifier.
    pub id: ContactId,
    /// What the contact is used for.
    pub kind: ContactKind,
    /// The name shown in the application.
    pub display_name: String,
    /// The email address.
    pub email: Option<String>,
    /// The phone number.
    pub phone: Option<String>,
    /// Whether the contact can be used in new documents.
    pub active: bool,
}
