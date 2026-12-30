/// Card size in units (the printed scan's units).
pub const CARD_WIDTH: f32 = 744.0;

pub const CARD_HEIGHT: f32 = 1040.0;

/// Outer border and colour field geometry.
pub const BORDER: &str = "#130f10";

pub const FIELD_X: f32 = 30.0;

pub const FIELD_Y: f32 = 30.0;

pub const FIELD_WIDTH: f32 = 684.0;

pub const FIELD_HEIGHT: f32 = 893.0;

/// Art geometry.
pub const ART_X: f32 = 55.0;

pub const ART_Y: f32 = 115.0;

pub const ART_WIDTH: f32 = 634.0;

pub const ART_HEIGHT: f32 = 465.0;

/// Title and type bar geometry and text sizes.
pub const TITLE_Y: f32 = 45.0;

pub const TITLE_HEIGHT: f32 = 69.0;

pub const NAME_TEXT_SIZE: f32 = 42.0;

pub const TYPE_Y: f32 = 582.0;

pub const TYPE_HEIGHT: f32 = 65.0;

pub const TYPE_TEXT_SIZE: f32 = 35.0;

pub const BAR_X: f32 = 44.0;

pub const BAR_WIDTH: f32 = 656.0;

/// Mana symbol size in the title bar, the gap before each symbol, and the set symbol box.
pub const MANA_SYMBOL_SIZE: f32 = 35.0;

pub const MANA_SYMBOL_GAP: f32 = 3.0;

pub const SET_SYMBOL_HEIGHT: f32 = 42.0;

pub const SET_SYMBOL_MAX_WIDTH: f32 = 62.0;

/// Bar border, padding inside it, and the elliptical corner radii of a bar.
pub const BAR_BORDER: f32 = 5.0;

pub const BAR_PADDING_LEFT: f32 = 15.0;

pub const BAR_PADDING_RIGHT: f32 = 14.0;

pub const BAR_RADIUS_X: f32 = 15.0;

pub const BAR_RADIUS_Y: f32 = 33.0;

/// Left edge of bar text, and the right edge of the bar's content.
pub const BAR_TEXT_X: f32 = BAR_X + BAR_BORDER + BAR_PADDING_LEFT;

pub const BAR_CONTENT_RIGHT: f32 = BAR_X + BAR_WIDTH - BAR_BORDER - BAR_PADDING_RIGHT;

/// Gap kept between the name and the mana cost, and between the type line and the set symbol.
pub const BAR_TEXT_GAP: f32 = 10.0;

/// How much the name and the type line are stretched taller than wide.
pub const NAME_STRETCH: f32 = 1.1;

pub const TYPE_STRETCH: f32 = 1.08;

/// Extra space after each word of the name and of the type line, at the full text size.
pub const NAME_WORD_SPACING: f32 = 2.5;

pub const TYPE_WORD_SPACING: f32 = 3.0;

/// The coloured backing behind the art and the text box.
pub const BACKING_X: f32 = 51.0;

pub const BACKING_Y: f32 = 106.0;

pub const BACKING_WIDTH: f32 = 642.0;

pub const BACKING_HEIGHT: f32 = 862.0;

/// Corner radii of the colour field: the small top corners and the large lower ones.
pub const FIELD_RADIUS_TOP: f32 = 14.0;

pub const FIELD_RADIUS_BOTTOM_X: f32 = 62.0;

pub const FIELD_RADIUS_BOTTOM_Y: f32 = 72.0;

/// Width of the art's dark border.
pub const ART_BORDER_WIDTH: f32 = 3.0;

/// Widest power/toughness text that stays inside its plate, and its smallest size.
pub const PT_MAX_TEXT_WIDTH: f32 = 100.0;

pub const PT_MIN_TEXT_SIZE: f32 = 12.0;

/// Smallest size a shrunken name or type line may reach.
pub const BAR_TEXT_MIN_SIZE: f32 = 4.0;

/// Text box geometry.
pub const TEXT_BOX_X: f32 = 56.0;

pub const TEXT_BOX_Y: f32 = 651.0;

pub const TEXT_BOX_WIDTH: f32 = 632.0;

pub const TEXT_BOX_HEIGHT: f32 = 310.0;

/// Power/toughness plate text size and baseline.
pub const PT_TEXT_SIZE: f32 = 42.0;

pub const PT_BASELINE_Y: f32 = 968.0;

/// Credits geometry and sizes.
pub const CREDITS_X: f32 = 48.0;

pub const CREDITS_Y: f32 = 969.0;

pub const CREDITS_COPYRIGHT_Y: f32 = 988.0;

pub const CREDITS_TEXT_SIZE: f32 = 17.5;

/// Line height of the two credits lines, and the gap before the artist after "EN".
pub const CREDITS_LINE_HEIGHT: f32 = 19.0;

pub const CREDITS_ARTIST_GAP: f32 = 8.0;

pub const COPYRIGHT_TEXT_SIZE: f32 = 17.0;
