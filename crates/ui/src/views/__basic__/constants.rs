/// Aspect ratio of a printed Magic card: 63:88.
pub const CARD_ASPECT: f32 = 63.0 / 88.0;

/// Corner radius of a printed Magic card as a fraction of its width: a card is 63 x 88 mm
/// and its corners are cut at a 3 mm radius (1/8 in, the print-shop standard; the MTG Wiki
/// also cites 2.5 mm, but we use 3 mm).
pub const CARD_CORNER_RATIO: f32 = 3.0 / 63.0;

/// Height of a full card in a hand.
pub const HAND_CARD_HEIGHT: f32 = 168.0;

/// Height of a pile card (library backs, graveyard top): the same real 63:88
/// size as a hand card so a pile reads as a deck.
pub const PILE_CARD_HEIGHT: f32 = HAND_CARD_HEIGHT;

/// Width of a pile card, derived from the 63:88 ratio.
pub const PILE_CARD_WIDTH: f32 = PILE_CARD_HEIGHT * 63.0 / 88.0;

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
pub const FIELD_ART_WIDTH: f32 = 100.0;

/// Height of the artwork on a battlefield card.
pub const FIELD_ART_HEIGHT: f32 = 74.0;

/// Corner radius of a battlefield field tile, which is not card-shaped.
pub const FIELD_TILE_RADIUS: f32 = 4.0;

/// Height of the title strip on a battlefield card.
pub const FIELD_TITLE_HEIGHT: f32 = 18.0;

/// Width of the border around a battlefield card.
pub const FIELD_BORDER: f32 = 2.0;

/// Width of a battlefield card, border included.
pub const FIELD_TILE_WIDTH: f32 = 2.0_f32.mul_add(FIELD_BORDER, FIELD_ART_WIDTH);

/// Height of a battlefield card, border included.
pub const FIELD_TILE_HEIGHT: f32 =
    2.0_f32.mul_add(FIELD_BORDER, FIELD_TITLE_HEIGHT + FIELD_ART_HEIGHT);

/// Maximum number of hand cards shown at once in the fan; more page via the slider.
pub const HAND_FAN_VISIBLE_MAX: usize = 10;

/// Width of the hand fan in px; the visible cards spread to fill it.
pub const HAND_FAN_WIDTH: f32 = 900.0;

/// Extra vertical room below the fan in px; edge cards drop by this much.
pub const HAND_FAN_EDGE_DROP: f32 = 14.0;

/// How far a hovered hand card lifts in px; un-hover eases back down.
pub const HAND_FAN_HOVER_LIFT: f32 = 20.0;

/// Width of the fan slider track in px.
pub const HAND_FAN_TRACK_WIDTH: f32 = 400.0;

/// Border of a card tile or count stack.
pub const CARD_BORDER: u32 = 0x0088_8888;

/// Background of a face-down card back.
pub const CARD_BACK_TINT: u32 = 0x001b_2a44;

/// Horizontal offset applied to a tapped card tile.
pub const TAPPED_CARD_TILE_OFFSET: f32 = 8.0;

/// Strength of the black overlay that darkens a tapped card's art.
pub const TAPPED_ART_DARKEN: f32 = 0.45;

/// Opacity of a tapped card tile.
pub const TAPPED_CARD_OPACITY: f32 = 0.75;

/// Tint of a land card tile.
pub const LAND_TINT: u32 = 0x002f_5a3c;

/// Tint of a creature card tile.
pub const CREATURE_TINT: u32 = 0x0054_3b2e;

/// Background of the life badge.
pub const LIFE_BADGE_BACKGROUND: u32 = 0x003a_3a4a;

/// Background of a library or graveyard stack.
pub const STACK_BACKGROUND: u32 = 0x0028_2828;
