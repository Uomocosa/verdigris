/// Preferred battlefield tile width in pixels; tiles shrink below this to fit.
pub const PREFERRED_FIELD_TILE_WIDTH: f32 = 104.0;

/// Preferred battlefield tile height in pixels; mirrors the field tile size.
pub const PREFERRED_FIELD_TILE_HEIGHT: f32 = 96.0;

/// Smallest uniform battlefield tile scale, relative to the preferred size.
pub const MIN_TILE_SCALE: f32 = 0.5;

/// Largest uniform battlefield tile scale, relative to the preferred size.
pub const MAX_TILE_SCALE: f32 = 1.5;

/// Hand cards shown at once in a landscape viewport.
pub const LANDSCAPE_HAND_VISIBLE_MAX: usize = 10;

/// Hand cards shown at once in a portrait viewport.
pub const PORTRAIT_HAND_VISIBLE_MAX: usize = 6;

/// Width of the hand fan in px in a wide viewport; the visible cards spread to
/// fill it. Narrower viewports shrink the fan to fit.
pub const HAND_FAN_WIDTH: f32 = 900.0;

/// Pile card height in a landscape viewport: an 800 px tall window has no room
/// for full-size piles next to the rows.
pub const LANDSCAPE_PILE_HEIGHT: f32 = 112.0;

/// Pile card height in a portrait viewport compact strip.
pub const PORTRAIT_PILE_HEIGHT: f32 = 72.0;
