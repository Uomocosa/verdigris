/// Forests in each player's library.
pub const FORESTS_IN_LIBRARY: usize = 10;

/// Grizzly Bears in each player's library.
pub const BEARS_IN_LIBRARY: usize = 10;

/// Forests in each player's opening hand.
pub const FORESTS_IN_HAND: usize = 4;

/// Grizzly Bears in each player's opening hand.
pub const BEARS_IN_HAND: usize = 3;

/// Default text colour.
pub const TEXT: u32 = 0x00e0_e0e0;

/// Colour of a pending-choice prompt in the header.
pub const CHOICE_TEXT: u32 = 0x00ff_d98a;

/// Dimming background of the game-over overlay (RRGGBBAA).
pub const WIN_OVERLAY: u32 = 0x0000_00cc;

/// Colour of the winner announcement.
pub const WIN_TEXT: u32 = 0x00ff_d166;

/// Plain dark stone colour: the fallback when a table picture is missing or
/// broken, and the board's root background.
pub const MAT_EDGE: u32 = 0x004c_4f52;

/// Dark band of the board's edge.
pub const TABLE_EDGE: u32 = 0x0023_282d;

/// Brass of the board's edge line, corner ornaments and midline.
pub const BRASS: u32 = 0x00d9_b56a;

/// Opacity of the brass line inside the board's edge.
pub const BRASS_LINE_OPACITY: f32 = 0.75;

/// Opacity of the brass midline.
pub const MIDLINE_OPACITY: f32 = 0.5;

/// Thickness of the brass midline at board scale 1, in pixels.
pub const MIDLINE_THICKNESS: f32 = 1.5;

/// Enlarged-card width on hover in portrait, in design pixels: the same 300 as the
/// landscape enlarged card, centred on the midline's height; it may cover the inner
/// edges of the creature rows but never the hovered card itself.
pub const PORTRAIT_INSPECT_CARD_WIDTH: f32 = 300.0;
