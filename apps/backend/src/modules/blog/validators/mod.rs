//! Messages en français : `.message(..)` n'accepte qu'un texte littéral (Laravel Rust 0.2).

mod author;
mod image;
mod post;
mod taxonomy;

pub use author::{StoreAuthor, UpdateAuthor};
pub use image::UploadImage;
pub use post::{PostFilters, StorePost, UpdatePost};
pub use taxonomy::{StoreCategory, StoreTag};
