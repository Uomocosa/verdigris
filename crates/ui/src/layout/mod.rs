#[path = "__basic__/mod.rs"]
mod basic;
mod board_layout;
mod constants;

pub use basic::{Corner, FieldRow, FieldSlot, Orientation};
pub use board_layout::BoardLayout;
pub use constants::{
    HAND_FAN_WIDTH, LANDSCAPE_HAND_VISIBLE_MAX, LANDSCAPE_PILE_HEIGHT, MAX_TILE_SCALE,
    MIN_TILE_SCALE, PORTRAIT_HAND_VISIBLE_MAX, PORTRAIT_PILE_HEIGHT, PREFERRED_FIELD_TILE_HEIGHT,
    PREFERRED_FIELD_TILE_WIDTH,
};
