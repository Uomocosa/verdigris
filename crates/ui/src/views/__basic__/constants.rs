use crate::layout;

/// Aspect ratio of a printed Magic card: 63:88.
pub const CARD_ASPECT: f32 = 63.0 / 88.0;

/// Down-right offset in px between stacked pile layers.
pub const PILE_STACK_OFFSET: f32 = layout::PILE_LAYER_OFFSET;

/// Underlayer count for a small pile (2-5 cards).
pub const PILE_STACK_SMALL: usize = 2;

/// Underlayer count for a medium pile (6-15 cards).
pub const PILE_STACK_MEDIUM: usize = 3;

/// Underlayer count for a large pile (16+ cards, capped).
pub const PILE_STACK_LARGE: usize = 4;

/// Corner radius of a face-down battlefield tile.
pub const FIELD_TILE_RADIUS: f32 = 8.0;

/// Width of the border around a face-down battlefield tile.
pub const FIELD_BORDER: f32 = 2.0;

/// Height of a battlefield card: the preferred tile height from `layout`
/// (the 140:110 shape), derived there in one place.
pub const FIELD_TILE_HEIGHT: f32 = layout::PREFERRED_FIELD_TILE_HEIGHT;

/// Distance the closest neighbours of a hovered card move aside, in px.
pub const HAND_FAN_NEAR_SPREAD: f32 = 24.0;

/// Distance the next neighbours of a hovered card move aside, in px.
pub const HAND_FAN_FAR_SPREAD: f32 = 12.0;

/// Blur of the cyan playable glow around a card, in px: cyan means only
/// "you can play this now" (one meaning per colour).
pub const CARD_GLOW_BLUR: f32 = 16.0;

/// Spread of the cyan playable glow around a card, in px.
pub const CARD_GLOW_SPREAD: f32 = 4.0;

/// Thin black frame around a card tile or count stack.
pub const CARD_BORDER: u32 = 0x0000_0000;

/// Background of a face-down card back.
pub const CARD_BACK_TINT: u32 = 0x001b_2a44;

/// Resting angle of a tapped tile, clockwise. The greying and the mark are
/// drawn into the tapped picture by `mirrorworks`.
pub const TAPPED_TILT_DEG: f32 = 12.0;

/// Dark rounded plate shared by life, phase and count badges (RRGGBBAA, 85%).
pub const PLATE_BACKGROUND: u32 = 0x1418_1cd9;

/// Background of a raised panel: question pill, lists, stack items and damage steppers (RRGGBBAA,
/// 95%).
pub const PANEL_BACKGROUND: u32 = 0x1418_1cf2;

/// Background of an unmarked list line (RRGGBBAA, 20%).
pub const LIST_LINE_BACKGROUND: u32 = 0x0b0d_1033;

/// Thin gold rim around a plate (RRGGBBAA, 60%).
pub const GOLD_RIM: u32 = 0xc9a2_4a99;

/// Faint gold rim used by an empty pile (RRGGBBAA, 25%).
pub const GOLD_RIM_FAINT: u32 = 0xc9a2_4a40;

/// Cyan shadow of a card that can be played now (RRGGBBAA, 63%).
pub const PLAYABLE_GLOW: u32 = 0x35d0_ffa0;

/// Hard ring drawn around the avatar of the player who has priority (117.1).
pub const PRIORITY_RING: u32 = 0x00ff_e2a0;

/// Soft glow around the avatar of the player who has priority (RRGGBBAA, 56%).
pub const PRIORITY_GLOW: u32 = 0xffc8_5a90;

/// Transparency of a button nothing can be pressed on.
pub const DISABLED_OPACITY: f32 = 0.45;

/// Drop shadow under the main button and the avatars: black at 67% (RRGGBBAA).
pub const BUTTON_SHADOW: u32 = 0x0000_00ab;

/// Gradient start of the brass avatar ring.
pub const AVATAR_RING_FROM: u32 = 0x00d9_b56a;

/// Gradient end of the brass avatar ring.
pub const AVATAR_RING_TO: u32 = 0x007a_5a25;

/// Gradient start of the life plate.
pub const LIFE_PLATE_FROM: u32 = 0x0030_343a;

/// Gradient end of the life plate.
pub const LIFE_PLATE_TO: u32 = 0x0015_171b;

/// Pale cream text on stone: count badges, turn text and toasts.
pub const CREAM_TEXT: u32 = 0x00f3_ead0;

/// Background of a count badge (RRGGBBAA, 91%).
pub const BADGE_BACKGROUND: u32 = 0x1417_1ce8;

/// Fill of the lit turn mark.
pub const PHASE_LIT: u32 = 0x00ff_d98a;

/// Edge of the lit turn mark.
pub const PHASE_LIT_EDGE: u32 = 0x00ff_f3d0;

/// Dark fill of a turn mark that is not lit (RRGGBBAA, 67%).
pub const PHASE_DARK: u32 = 0x0b0d_10aa;

/// Orange-gold rim for a hovered or inspected card.
pub const SELECTED_GLOW: u32 = 0xffa5_31ff;

/// Drop shadow under every card and plate: black at 60% (RRGGBBAA).
pub const CARD_SHADOW: u32 = 0x0000_0099;

/// Near card shadow from the plan: `0 1 2 black 73%` at a unit of a 140px-wide card (RRGGBBAA).
pub const CARD_SHADOW_NEAR: u32 = 0x0000_00bb;

/// Far card shadow from the plan: `0 7 14 black 53%` at a unit of a 140px-wide card (RRGGBBAA).
pub const CARD_SHADOW_FAR: u32 = 0x0000_0088;

/// Gradient start of the local player's avatar.
pub const PLAYER_ONE_TINT: u32 = 0x003f_8fdc;

/// Gradient end of the local player's avatar.
pub const PLAYER_ONE_SHADE: u32 = 0x001d_4a78;

/// Gradient start of the opponent's avatar.
pub const PLAYER_TWO_TINT: u32 = 0x00d0_523f;

/// Gradient end of the opponent's avatar.
pub const PLAYER_TWO_SHADE: u32 = 0x007a_2018;

/// Gradient start of the main action button.
pub const PRIMARY_FROM: u32 = 0x00f0_8a34;

/// Gradient end of the main action button.
pub const PRIMARY_TO: u32 = 0x00b9_500f;

/// Gradient start of the main action button under the mouse: a bit lighter.
pub const PRIMARY_HOVER_FROM: u32 = 0x00ff_a04d;

/// Gradient end of the main action button under the mouse: a bit lighter.
pub const PRIMARY_HOVER_TO: u32 = 0x00cd_6520;

/// Gradient start of a quiet button.
pub const QUIET_FROM: u32 = 0x003b_4048;

/// Gradient end of a quiet button.
pub const QUIET_TO: u32 = 0x0023_272d;

/// Fixed width of the About panel and the first-run dialog (RRGGBBAA-free, pixels).
pub const ABOUT_PANEL_WIDTH: f32 = 460.0;

/// Maximum height of the About panel as a fraction of the window height.
pub const ABOUT_PANEL_MAX_HEIGHT: f32 = 0.8;

/// Gap between the sections of the About panel, in pixels.
pub const ABOUT_SECTION_GAP: f32 = 12.0;

/// Corner radius of the About panel, in pixels.
pub const ABOUT_PANEL_RADIUS: f32 = 14.0;

/// Horizontal padding of the About panel, in pixels.
pub const ABOUT_PANEL_PADDING_X: f32 = 28.0;

/// Vertical padding of the About panel, in pixels.
pub const ABOUT_PANEL_PADDING_Y: f32 = 18.0;

/// Line height of the legal block, in pixels.
pub const ABOUT_LEGAL_LINE_HEIGHT: f32 = 16.0;

/// Corner radius of a download choice row, in pixels.
pub const DOWNLOAD_ROW_RADIUS: f32 = 8.0;

/// Horizontal padding of a download choice row, in pixels.
pub const DOWNLOAD_ROW_PADDING_X: f32 = 12.0;

/// Vertical padding of a download choice row, in pixels.
pub const DOWNLOAD_ROW_PADDING_Y: f32 = 8.0;

/// Diameter of the gold dot marking the selected download choice, in pixels.
pub const DOWNLOAD_DOT_DIAMETER: f32 = 10.0;

/// Horizontal padding of the small cache button, in pixels.
pub const CACHE_BUTTON_PADDING_X: f32 = 10.0;

/// Vertical padding of the small cache button, in pixels.
pub const CACHE_BUTTON_PADDING_Y: f32 = 4.0;

/// Corner radius of the small cache button, in pixels.
pub const CACHE_BUTTON_RADIUS: f32 = 6.0;

/// Horizontal padding of the first-run Continue button, in pixels.
pub const CONTINUE_BUTTON_PADDING_X: f32 = 18.0;

/// Vertical padding of the first-run Continue button, in pixels.
pub const CONTINUE_BUTTON_PADDING_Y: f32 = 6.0;

/// Corner radius of the first-run Continue button, in pixels.
pub const CONTINUE_BUTTON_RADIUS: f32 = 8.0;

/// Text colour at 15% opacity, used for a resting download row border (RRGGBBAA).
pub const TEXT_BORDER: u32 = 0xe0e0_e026;

/// Text colour at 25% opacity, used for the small cache button border (RRGGBBAA).
pub const TEXT_BORDER_BUTTON: u32 = 0xe0e0_e040;

/// Text colour at 60% opacity, used for secondary text (RRGGBBAA).
pub const TEXT_SUBDUED: u32 = 0xe0e0_e099;

/// Text colour at 75% opacity, used for the legal block (RRGGBBAA).
pub const TEXT_LEGAL: u32 = 0xe0e0_e0bf;

/// Gold rim at 12% opacity, used as the selected row's background (RRGGBBAA).
pub const GOLD_WASH: u32 = 0xc9a2_4a1f;

/// Fully opaque gold rim, used for the selected row dot and hover borders (RRGGBBAA).
pub const GOLD_SOLID: u32 = 0xc9a2_4aff;

/// Estimated width of one Inter character, in em: how button and list
/// labels are measured before they are drawn.
pub const CHAR_WIDTH_EM: f32 = 0.56;

/// Font size of a list line, in design pixels.
pub const LIST_TEXT_SIZE: f32 = 14.0;

/// Side space a list line needs beyond its text, in design pixels: the
/// panel padding plus the line padding on both sides.
pub const LIST_SIDE_PADDING: f32 = 52.0;
