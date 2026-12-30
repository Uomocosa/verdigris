/// Width and height of a battlefield card in its own units.
pub const CARD_WIDTH: f32 = 140.0;

pub const CARD_HEIGHT: f32 = 110.0;

/// Black border padding: sides, top and bottom.
pub const BORDER_SIDE: f32 = 5.0;

pub const BORDER_TOP: f32 = 5.0;

pub const BORDER_BOTTOM: f32 = 9.0;

/// Corner radii of the coloured band: small at the top, round at the bottom.
pub const BAND_RADIUS_TOP: f32 = 3.0;

pub const BAND_RADIUS_BOTTOM: f32 = 13.0;

/// Name bar geometry inside the band: its inset from the band edges, its border
/// and padding, and its elliptical corner radii before CSS radius scaling.
pub const NAME_BAR_INSET_X: f32 = 2.0;

pub const NAME_BAR_TOP: f32 = 1.5;

pub const NAME_BAR_HEIGHT: f32 = 17.0;

pub const NAME_BAR_BORDER: f32 = 1.3;

pub const NAME_BAR_PADDING_X: f32 = 5.0;

pub const NAME_BAR_RADIUS_X: f32 = 4.0;

pub const NAME_BAR_RADIUS_Y: f32 = 9.0;

/// Name text size in units, the smallest size it may shrink to, and how many
/// characters a name may have before the smaller size is used.
pub const NAME_TEXT_SIZE: f32 = 12.0;

pub const NAME_TEXT_SIZE_LONG: f32 = 10.2;

pub const NAME_TEXT_SIZE_MIN: f32 = 8.0;

pub const NAME_LONG_OVER: usize = 17;

/// Ink of the name and of the power/toughness plate.
pub const TITLE_INK: &str = "#15120d";

/// Art geometry inside the band: padding on the sides, top and bottom, its
/// corner radius, its dark border colour, and the vertical focus of the crop.
pub const ART_PADDING_X: f32 = 5.0;

pub const ART_PADDING_TOP: f32 = 19.0;

pub const ART_PADDING_BOTTOM: f32 = 4.0;

pub const ART_RADIUS: f32 = 1.5;

pub const ART_BORDER: &str = "#0d0b09";

pub const ART_FOCUS_Y: f32 = 0.3;

/// Power/toughness plate size, text size, position from the card edges, text
/// padding when it grows, and its elliptical corner radii.
pub const PT_WIDTH: f32 = 42.0;

pub const PT_HEIGHT: f32 = 21.0;

pub const PT_TEXT_SIZE: f32 = 16.0;

pub const PT_RIGHT: f32 = 3.0;

pub const PT_BOTTOM: f32 = 3.0;

pub const PT_TEXT_PADDING_X: f32 = 8.0;

pub const PT_RADIUS_X: f32 = 5.0;

pub const PT_RADIUS_Y: f32 = 11.0;

/// Keyword badge square and its inset from the left and bottom card edges, and
/// the gap between badges.
pub const BADGE_SIZE: f32 = 19.0;

pub const BADGE_INSET_X: f32 = 4.0;

pub const BADGE_INSET_BOTTOM: f32 = 4.0;

pub const BADGE_GAP: f32 = 2.0;

/// Counter circle diameter, text size, top inset, and inset of its right edge
/// from the card edge (the mock-up lets it stick out 5 units; the picture
/// stays 140 by 110, so it is moved inside instead).
pub const COUNTER_SIZE: f32 = 24.0;

pub const COUNTER_TEXT_SIZE: f32 = 12.0;

pub const COUNTER_TEXT_SIZE_SMALL: f32 = 9.0;

pub const COUNTER_TOP: f32 = 14.0;

pub const COUNTER_RIGHT_INSET: f32 = 3.0;

/// Most counter kinds shown as badges before an ellipsis badge.
pub const COUNTER_MAX_KINDS: usize = 3;

/// Diameter of the tapped mark and its centre as fractions of the card size.
pub const TAPPED_MARK_SIZE: f32 = 44.0;

pub const TAPPED_MARK_CENTRE_X: f32 = 0.5;

pub const TAPPED_MARK_CENTRE_Y: f32 = 0.54;

/// Colour matrix of a tapped card: saturation 0.25 then brightness 0.72.
pub const TAPPED_COLOR_MATRIX: &str =
    "0.29502 0.3861 0.03888 0 0 0.11502 0.5661 0.03888 0 0 0.11502 0.3861 0.21888 0 0 0 0 0 1 0";

/// Colours of badges, counters and the tapped mark.
pub const BADGE_FILL: &str = "#14171c";

pub const BADGE_BORDER: &str = "#d8c48a";

pub const BADGE_ICON_INK: &str = "#f3ead0";

pub const COUNTER_COLOR_TOP: &str = "#3d6fe0";

pub const COUNTER_BOTTOM: &str = "#1f3f9c";

pub const COUNTER_BORDER: &str = "#dfe8ff";

pub const TAPPED_MARK_FILL: &str = "#0b0d10";
