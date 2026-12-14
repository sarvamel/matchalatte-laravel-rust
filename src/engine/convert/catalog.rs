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

pub(crate) fn product_view(product: nanasmadu_laravel::Product) -> crate::structs::ProductView {
    crate::structs::ProductView {
        id: product.id.into(),
        item_id: product.item_id.into(),
        category: product.category,
        stock_mode: crate::structs::StockMode::from_dependency(product.stock_mode),
        active: product.active,
    }
}

pub(crate) fn variant_view(variant: nanasmadu_laravel::Variant) -> crate::structs::VariantView {
    crate::structs::VariantView {
        id: variant.id.into(),
        product_id: variant.product_id.into(),
        key: variant.key,
        name: variant.name,
        sort: variant.sort,
        active: variant.active,
    }
}

pub(crate) fn price_view(price: nanasmadu_laravel::Price) -> crate::structs::PriceView {
    crate::structs::PriceView {
        id: price.id.into(),
        product_id: price.product_id.into(),
        variant_id: price.variant_id.map(Into::into),
        outlet_key: price.outlet_key,
        channel: crate::engine::convert::channel_view(price.channel),
        amount: price.amount,
        currency: price.currency,
    }
}
