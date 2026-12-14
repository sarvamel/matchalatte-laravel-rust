use crate::structs::ids::ItemId;

/// One consumed ingredient line of a recipe.
#[derive(Clone, Debug)]
pub struct NewRecipeLine {
    /// The consumed item.
    pub item_id: ItemId,
    /// The quantity in `unit`.
    pub quantity: i64,
    /// The unit of `quantity`.
    pub unit: String,
}

impl NewRecipeLine {
    /// A line consuming `quantity` units of `item_id`.
    pub fn new(item_id: ItemId, quantity: i64, unit: impl Into<String>) -> Self {
        Self {
            item_id,
            quantity,
            unit: unit.into(),
        }
    }
}
