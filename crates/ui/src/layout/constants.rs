/// Preferred battlefield tile width in pixels; tiles shrink below this to fit.
pub const PREFERRED_FIELD_TILE_WIDTH: f32 = 110.0;

/// Preferred battlefield tile height in pixels: the battlefield shape is
/// 140:110, so the height follows the preferred width in this one place.
pub const PREFERRED_FIELD_TILE_HEIGHT: f32 = PREFERRED_FIELD_TILE_WIDTH * 110.0 / 140.0;

/// Clearance between the midline seam and each player's nearest battlefield row.
pub const BATTLEFIELD_SEAM_GAP: f32 = 24.0;

/// Smallest uniform battlefield tile scale, relative to the preferred size.
pub const MIN_TILE_SCALE: f32 = 0.5;

/// Largest uniform battlefield tile scale, relative to the preferred size.
pub const MAX_TILE_SCALE: f32 = 1.5;

/// Largest battlefield tile scale in a landscape viewport.
pub const LANDSCAPE_MAX_TILE_SCALE: f32 = 1.2;

/// Horizontal gap between adjacent battlefield tiles.
pub const FIELD_TILE_GAP: f32 = 12.0;

/// Vertical gap between adjacent battlefield rows.
pub const FIELD_ROW_GAP: f32 = 16.0;

/// Hand cards shown at once in a landscape viewport.
pub const LANDSCAPE_HAND_VISIBLE_MAX: usize = 10;

/// Hand cards shown at once in a portrait viewport.
pub const PORTRAIT_HAND_VISIBLE_MAX: usize = 6;

/// Width of the hand fan in px in a wide viewport; the visible cards spread to
/// fill it. Narrower viewports shrink the fan to fit.
pub const HAND_FAN_WIDTH: f32 = 900.0;

/// Pile card height in a landscape viewport: a side-edge pile stays compact.
pub const LANDSCAPE_PILE_HEIGHT: f32 = 70.0;

/// Pile card height in a portrait viewport compact strip.
pub const PORTRAIT_PILE_HEIGHT: f32 = 70.0;
