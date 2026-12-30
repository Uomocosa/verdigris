/// Rules text size in full-card units, its line height ratio and padding.
pub const TEXT_SIZE: f32 = 35.5;

pub const LINE_HEIGHT_RATIO: f32 = 1.045;

pub const PADDING_X: f32 = 10.0;

pub const PADDING_TOP: f32 = 12.0;

pub const PADDING_BOTTOM: f32 = 26.0;

/// Smallest rules text size when shrinking to fit, and the step down to it.
pub const MIN_TEXT_SIZE: f32 = 18.0;

pub const TEXT_STEP: f32 = 0.5;

/// Letter spacing at full size; it scales in proportion when the text shrinks.
pub const LETTER_SPACING: f32 = -0.2;

/// Ink colour of printed rules and flavour text.
pub const TEXT_INK: &str = "#141010";

/// Extra space between two rules paragraphs at full size.
pub const PARAGRAPH_GAP: f32 = 8.0;

/// The fine line above the flavour text: gap above it, gap below it, its height.
pub const FLAVOR_LINE_ABOVE: f32 = 15.0;

pub const FLAVOR_LINE_BELOW: f32 = 13.0;

pub const FLAVOR_LINE_HEIGHT: f32 = 2.0;

/// A symbol in the text is drawn at this share of the text size, with this gap
/// (both as a share of the text size) before a symbol that follows a symbol.
pub const SYMBOL_SIZE_RATIO: f32 = 0.78;

pub const SYMBOL_GAP_RATIO: f32 = 0.08;

/// Glyph baseline and symbol top, as a share of the text size from the line top.
pub const TEXT_BASELINE_RATIO: f32 = 0.83;

pub const SYMBOL_TOP_RATIO: f32 = 0.64;

/// Left and top of the power/toughness panel on the full card; no row of text
/// may run under it, so rows that reach its top stay left of its left edge.
pub const PT_PANEL_LEFT: f32 = 580.0;

pub const PT_PANEL_TOP: f32 = 923.0;
