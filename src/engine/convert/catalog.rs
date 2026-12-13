//! Catalogue records and their contract view.

use crate::structs::{ItemKind, ItemView};

fn item_kind(value: nanasmadu_laravel::ItemKind) -> ItemKind {
    match value {
        nanasmadu_laravel::ItemKind::Ingredient => ItemKind::Ingredient,
        nanasmadu_laravel::ItemKind::Product => ItemKind::Product,
    }
}

pub(crate) fn item_view(item: nanasmadu_laravel::Item) -> ItemView {
    ItemView {
        id: item.id.into(),
        key: item.key,
        name: item.name,
        kind: item_kind(item.kind),
        base_unit: item.base_unit,
        active: item.active,
    }
}
