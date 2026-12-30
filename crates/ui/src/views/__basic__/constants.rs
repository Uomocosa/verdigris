use crate::layout;

/// Aspect ratio of a printed Magic card: 63:88.
pub const CARD_ASPECT: f32 = 63.0 / 88.0;

/// Corner radius of a printed Magic card as a fraction of its width: a card is 63 x 88 mm
/// and its corners are cut at a 3 mm radius (1/8 in, the print-shop standard; the MTG Wiki
/// also cites 2.5 mm, but we use 3 mm).
pub const CARD_CORNER_RATIO: f32 = 3.0 / 63.0;

/// Height of a full card in a hand.
pub const HAND_CARD_HEIGHT: f32 = 190.0;

/// Fraction of a hand card's height that stays above the window's bottom edge.
pub const HAND_CARD_VISIBLE_FRACTION: f32 = 0.65;

/// Fraction of a card's width between the centres of two neighbouring hand cards.
pub const HAND_FAN_STRIDE_RATIO: f32 = 0.55;

/// Height of one face-down card in the opponent's hidden hand strip.
pub const HIDDEN_HAND_CARD_HEIGHT: f32 = 56.0;

/// Horizontal stride between face-down cards in the hidden hand strip.
pub const HIDDEN_HAND_STRIDE: f32 = 14.0;

/// Down-right offset in px between stacked pile layers.
pub const PILE_STACK_OFFSET: f32 = 5.0;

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

/// Width of a battlefield card: the preferred tile width from `layout`.
pub const FIELD_TILE_WIDTH: f32 = layout::PREFERRED_FIELD_TILE_WIDTH;

/// Height of a battlefield card: the preferred tile height from `layout`
/// (the 140:110 shape), derived there in one place.
pub const FIELD_TILE_HEIGHT: f32 = layout::PREFERRED_FIELD_TILE_HEIGHT;

/// Extra vertical room below the fan in px; edge cards drop by this much.
pub const HAND_FAN_EDGE_DROP: f32 = 30.0;

/// Maximum tilt of a hand-fan edge card in degrees; the centre card sits at zero.
pub const HAND_FAN_MAX_TILT_DEG: f32 = 12.0;

/// How far a hovered hand card lifts in px; un-hover eases back down.
pub const HAND_FAN_HOVER_LIFT: f32 = 120.0;

/// Size of a hovered hand card relative to its resting size.
pub const HAND_FAN_HOVER_SCALE: f32 = 1.25;

/// Distance the closest neighbours of a hovered card move aside, in px.
pub const HAND_FAN_NEAR_SPREAD: f32 = 24.0;

/// Distance the next neighbours of a hovered card move aside, in px.
pub const HAND_FAN_FAR_SPREAD: f32 = 12.0;

/// Blur of the cyan glow around an actionable card, in px.
pub const CARD_GLOW_BLUR: f32 = 14.0;

/// Spread of the cyan glow around an actionable card, in px.
pub const CARD_GLOW_SPREAD: f32 = 2.0;

/// Width of the fan slider track in px.
pub const HAND_FAN_TRACK_WIDTH: f32 = 400.0;

/// Thin black frame around a card tile or count stack.
pub const CARD_BORDER: u32 = 0x0000_0000;

/// Background of a face-down card back.
pub const CARD_BACK_TINT: u32 = 0x001b_2a44;

/// Resting angle of a tapped tile, clockwise. The greying and the mark are
/// drawn into the tapped picture by `mirrorworks`.
pub const TAPPED_TILT_DEG: f32 = 12.0;

/// Background of the life badge.
pub const LIFE_BADGE_BACKGROUND: u32 = 0x003a_3a4a;

/// Background of a library or graveyard stack.
pub const STACK_BACKGROUND: u32 = 0x0028_2828;

/// Dark rounded plate shared by life, phase and count badges (RRGGBBAA, 85%).
pub const PLATE_BACKGROUND: u32 = 0x1418_1cd9;

/// Thin gold rim around a plate (RRGGBBAA, 60%).
pub const GOLD_RIM: u32 = 0xc9a2_4a99;

/// Faint gold rim used by an empty pile (RRGGBBAA, 25%).
pub const GOLD_RIM_FAINT: u32 = 0xc9a2_4a40;

/// Cyan rim/shadow for a card or action that can be taken (RRGGBBAA, 90%).
pub const ACTIONABLE_GLOW: u32 = 0x35d0_ffe6;

/// Orange-gold rim for a hovered or inspected card.
pub const SELECTED_GLOW: u32 = 0xffa5_31ff;

/// Drop shadow under every card and plate: black at 60% (RRGGBBAA).
pub const CARD_SHADOW: u32 = 0x0000_0099;

/// Near card shadow from the plan: `0 1 2 black 73%` at a unit of a 140px-wide card (RRGGBBAA).
pub const CARD_SHADOW_NEAR: u32 = 0x0000_00bb;

/// Far card shadow from the plan: `0 7 14 black 53%` at a unit of a 140px-wide card (RRGGBBAA).
pub const CARD_SHADOW_FAR: u32 = 0x0000_0088;

/// Diameter of a player's round avatar.
pub const AVATAR_SIZE: f32 = 72.0;

/// Width of the life plate overlapping the avatar bottom.
pub const LIFE_PLATE_WIDTH: f32 = 44.0;

/// Height of the life plate overlapping the avatar bottom.
pub const LIFE_PLATE_HEIGHT: f32 = 28.0;

/// Distance the life plate hangs below the round avatar.
pub const LIFE_PLATE_OVERHANG: f32 = 8.0;

/// Gap between the local hand's visible top and the lowest battlefield row; for the
/// opponent, between the avatar's life plate and the highest battlefield row.
pub const AVATAR_FIELD_CLEARANCE: f32 = 16.0;

/// Bottom inset of the local avatar from the window's bottom edge.
pub const AVATAR_BOTTOM_INSET: f32 = 12.0;

/// Nominal distance from the unshifted leftmost hand card's left edge to the avatar's
/// centre; raised when needed to clear the hovered card's lift path.
pub const AVATAR_FAN_CENTRE_OFFSET: f32 = 24.0;

/// Minimum clear space between the avatar and the fan, the piles and the hover lift path.
pub const AVATAR_SIDE_CLEARANCE: f32 = 8.0;

/// Top inset of the opponent's avatar within its half of the board.
pub const OPPONENT_SEAT_TOP: f32 = 8.0;

/// Gradient start of the local player's avatar.
pub const PLAYER_ONE_TINT: u32 = 0x002f_6fb0;

/// Gradient end of the local player's avatar.
pub const PLAYER_ONE_SHADE: u32 = 0x001d_4a78;

/// Gradient start of the opponent's avatar.
pub const PLAYER_TWO_TINT: u32 = 0x00b0_3a2f;

/// Gradient end of the opponent's avatar.
pub const PLAYER_TWO_SHADE: u32 = 0x007a_2018;

/// Gradient start of the glowing primary action button.
pub const PRIMARY_FROM: u32 = 0x002a_7fd4;

/// Gradient end of the glowing primary action button.
pub const PRIMARY_TO: u32 = 0x001a_4f9a;

/// Width of the primary action button.
pub const PRIMARY_WIDTH: f32 = 180.0;

/// Height of the primary action button.
pub const PRIMARY_HEIGHT: f32 = 48.0;

/// Muted grey for phase text and secondary actions.
pub const MUTED_TEXT: u32 = 0x00c8_c8c8;

/// Diameter of the round count badge on a pile.
pub const COUNT_BADGE_SIZE: f32 = 20.0;

/// Blur and spread of the primary button's cyan glow in pixels.
pub const PRIMARY_GLOW_BLUR: f32 = 14.0;
pub const PRIMARY_GLOW_SPREAD: f32 = 2.0;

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

/// Diameter of the round information button on the board, in pixels.
pub const INFO_BUTTON_DIAMETER: f32 = 26.0;

/// Distance from the top edge of the window to the information button, in pixels.
pub const INFO_BUTTON_TOP: f32 = 92.0;

/// Distance from the right edge of the window to the information button, in pixels.
pub const INFO_BUTTON_RIGHT: f32 = 16.0;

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
