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

/// Height of a pile card (library backs, graveyard top): the same real 63:88
/// size as a hand card so a pile reads as a deck.
pub const PILE_CARD_HEIGHT: f32 = HAND_CARD_HEIGHT;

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

/// Width of the artwork on a battlefield card.
pub const FIELD_ART_WIDTH: f32 = 106.0;

/// Height of the artwork on a battlefield card.
pub const FIELD_ART_HEIGHT: f32 = 96.0;

/// Corner radius of a battlefield field tile, which is not card-shaped.
pub const FIELD_TILE_RADIUS: f32 = 8.0;

/// Height of the name strip laid over a battlefield card's art.
pub const FIELD_TITLE_HEIGHT: f32 = 20.0;

/// Width of the border around a battlefield card.
pub const FIELD_BORDER: f32 = 2.0;

/// Width of a battlefield card, border included.
pub const FIELD_TILE_WIDTH: f32 = 2.0_f32.mul_add(FIELD_BORDER, FIELD_ART_WIDTH);

/// Height of a battlefield card, border included.
pub const FIELD_TILE_HEIGHT: f32 = 2.0_f32.mul_add(FIELD_BORDER, FIELD_ART_HEIGHT);

/// Extra vertical room below the fan in px; edge cards drop by this much.
pub const HAND_FAN_EDGE_DROP: f32 = 30.0;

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

/// Horizontal offset applied to a tapped card tile.
pub const TAPPED_CARD_TILE_OFFSET: f32 = 8.0;

/// Strength of the black overlay that darkens a tapped card's art.
pub const TAPPED_ART_DARKEN: f32 = 0.45;

/// Opacity of a tapped card tile: 70% brightness.
pub const TAPPED_CARD_OPACITY: f32 = 0.70;

/// Tint of a land card tile.
pub const LAND_TINT: u32 = 0x002f_5a3c;

/// Tint of a creature card tile.
pub const CREATURE_TINT: u32 = 0x0054_3b2e;

/// Background of the life badge.
pub const LIFE_BADGE_BACKGROUND: u32 = 0x003a_3a4a;

/// Background of a library or graveyard stack.
pub const STACK_BACKGROUND: u32 = 0x0028_2828;

/// Height of the enlarged card in the hover inspect panel (twice a hand card).
pub const INSPECT_CARD_HEIGHT: f32 = 336.0;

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

/// Diameter of a player's round avatar.
pub const AVATAR_SIZE: f32 = 72.0;

/// Width of the life plate overlapping the avatar bottom.
pub const LIFE_PLATE_WIDTH: f32 = 44.0;

/// Height of the life plate overlapping the avatar bottom.
pub const LIFE_PLATE_HEIGHT: f32 = 28.0;

/// Distance the life plate hangs below the round avatar.
pub const LIFE_PLATE_OVERHANG: f32 = 8.0;

/// Gap between an avatar's nearest edge and the battlefield rows in its half.
pub const AVATAR_FIELD_CLEARANCE: f32 = 16.0;

/// Gap between the local avatar's life plate and the visible top of the hand.
pub const AVATAR_HAND_GAP: f32 = 6.0;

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
