use crate::structs::enums::ItemKind;

/// The values needed to create a catalogue item.
#[derive(Clone, Debug)]
pub struct NewItem {
    /// The stable key.
    pub key: String,
    /// The display name.
    pub name: String,
    /// Whether the item is an ingredient or a product.
    pub kind: ItemKind,
    /// The standard base unit code.
    pub base_unit: String,
    /// The opaque ledger key, when the item holds stock.
    pub ledger_key: Option<String>,
    /// Whether the item starts active.
    pub active: bool,
}

impl NewItem {
    fn base(key: impl Into<String>, name: impl Into<String>, kind: ItemKind, base_unit: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            kind,
            base_unit: base_unit.into(),
            ledger_key: None,
            active: true,
        }
    }

    /// An ingredient. It must be given a ledger key.
    pub fn ingredient(
        key: impl Into<String>,
        name: impl Into<String>,
        base_unit: impl Into<String>,
        ledger_key: impl Into<String>,
    ) -> Self {
        Self {
            ledger_key: Some(ledger_key.into()),
            ..Self::base(key, name, ItemKind::Ingredient, base_unit)
        }
    }

    /// A product item. The ledger key is optional here and checked when the
    /// product row is created.
    pub fn product(key: impl Into<String>, name: impl Into<String>, base_unit: impl Into<String>) -> Self {
        Self::base(key, name, ItemKind::Product, base_unit)
    }

    /// Set the ledger key.
    pub fn ledger_key(mut self, ledger_key: impl Into<String>) -> Self {
        self.ledger_key = Some(ledger_key.into());
        self
    }

    /// Set whether the item starts active.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}
