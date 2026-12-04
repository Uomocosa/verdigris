#[path = "__basic__/mod.rs"]
mod basic;
mod board_layout;
mod constants;

pub use basic::{Corner, FieldRow, FieldSlot, Orientation};
pub use board_layout::BoardLayout;
pub use constants::{
    BATTLEFIELD_SEAM_GAP, FIELD_ROW_GAP, FIELD_TILE_GAP, HAND_FAN_WIDTH,
    LANDSCAPE_HAND_VISIBLE_MAX, LANDSCAPE_MAX_TILE_SCALE, LANDSCAPE_PILE_HEIGHT, MAX_TILE_SCALE,
    MIN_TILE_SCALE, PORTRAIT_HAND_VISIBLE_MAX, PORTRAIT_PILE_HEIGHT, PREFERRED_FIELD_TILE_HEIGHT,
    PREFERRED_FIELD_TILE_WIDTH,
};
