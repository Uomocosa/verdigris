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
pub const CHOICE_TEXT: u32 = 0x00ff_d166;

/// Dimming background of the game-over overlay (RRGGBBAA).
pub const WIN_OVERLAY: u32 = 0x0000_00cc;

/// Colour of the winner announcement.
pub const WIN_TEXT: u32 = 0x00ff_d166;

/// Lit centre of the procedural playmat.
pub const MAT_CENTER: u32 = 0x004a_5c4e;

/// Dark vignette edge of the playmat.
pub const MAT_EDGE: u32 = 0x000d_1210;

/// Opacity of the black vignette over the playmat's outer edge.
pub const VIGNETTE_OPACITY: f32 = 0.85;

/// Fraction of the shorter viewport axis covered by the vignette.
pub const VIGNETTE_WIDTH: f32 = 0.30;

/// Warm painted highlight over the playmat (RRGGBBAA, 6%).
pub const MAT_HIGHLIGHT: u32 = 0xffd9_900f;

/// The Arena red seam across the board's vertical middle (RRGGBBAA).
pub const MIDLINE: u32 = 0xd046_2aff;

/// Soft orange glow around the red seam (RRGGBBAA, 30%).
pub const MIDLINE_GLOW: u32 = 0xff5a_2a4d;

/// Thickness of the red seam in pixels.
pub const MIDLINE_HEIGHT: f32 = 3.0;

/// Height of the soft glow band centred on the seam, in pixels.
pub const MIDLINE_GLOW_BLUR: f32 = 40.0;
