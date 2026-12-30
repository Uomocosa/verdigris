#[path = "__basic__/mod.rs"]
mod basic;
pub mod constants;
mod text_box;

pub use basic::structs::Rectangle;
pub use text_box::TextBox;
