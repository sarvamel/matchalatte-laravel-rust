//! Catalogue inputs and views.

mod new_item;
mod new_price;
mod new_product;
mod new_variant;
mod price_view;
mod product_view;
mod variant_view;

pub use new_item::NewItem;
pub use new_price::NewPrice;
pub use new_product::NewProduct;
pub use new_variant::NewVariant;
pub use price_view::PriceView;
pub use product_view::ProductView;
pub use variant_view::VariantView;
