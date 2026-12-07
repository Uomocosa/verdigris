/// Reference card width; every card measurement scales with `width / 190`.
pub const CARD_REFERENCE_WIDTH: f32 = 190.0;

/// Corner radius of a battlefield card's frame as a fraction of its tile width.
pub const FIELD_FRAME_CORNER_RATIO: f32 = 0.07;

/// Padding inside a battlefield card's frame, in px at a 110px tile.
pub const FIELD_PADDING_PX: f32 = 3.0;

/// Width of a battlefield card's colour rim, in px at a 110px tile.
pub const FIELD_RIM_PX: f32 = 2.0;

/// Height of a battlefield card's name bar as a fraction of its tile width.
pub const FIELD_NAME_BAR_RATIO: f32 = 0.17;

/// Name font size on a battlefield card as a fraction of its tile width.
pub const FIELD_NAME_TEXT_RATIO: f32 = 0.10;

/// Width of a battlefield card's power/toughness box as a fraction of its tile width.
pub const FIELD_PT_WIDTH_RATIO: f32 = 0.36;

/// Height of a battlefield card's power/toughness box as a fraction of its tile width.
pub const FIELD_PT_HEIGHT_RATIO: f32 = 0.19;

/// Power/toughness font size on a battlefield card as a fraction of its tile width.
pub const FIELD_PT_TEXT_RATIO: f32 = 0.12;

/// Width of the enlarged card in the inspect panel.
pub const INSPECT_CARD_WIDTH: f32 = 300.0;

/// Width of a card drawn for a stack zone.
pub const STACK_CARD_WIDTH: f32 = 120.0;

/// Corner radius of the card's outer frame as a fraction of card width.
pub const FRAME_CORNER_RATIO: f32 = 0.045;

/// Inner padding of the frame as a fraction of card width (4px at the reference size).
pub const FRAME_PADDING_RATIO: f32 = 4.0 / CARD_REFERENCE_WIDTH;

/// Width of the frame's inner rim and of the bar borders (2px at the reference size).
pub const RIM_WIDTH_RATIO: f32 = 2.0 / CARD_REFERENCE_WIDTH;

/// Width of the art's black border (1px at the reference size).
pub const ART_BORDER_RATIO: f32 = 1.0 / CARD_REFERENCE_WIDTH;

/// Fill of the card's outer frame.
pub const FRAME_FILL: u32 = 0x0011_1111;

/// Top colour of the parchment bars.
pub const PARCHMENT_FROM: u32 = 0x00f2_ead8;

/// Bottom colour of the parchment bars.
pub const PARCHMENT_TO: u32 = 0x00d9_cfb8;

/// Fill of the rules text box (RRGGBBAA, 92%).
pub const TEXT_BOX_FILL: u32 = 0xeee7_d7eb;

/// Dark ink for names, type lines and rules text.
pub const INK: u32 = 0x001a_1a1a;

/// Height of the name bar as a fraction of card width.
pub const NAME_BAR_HEIGHT_RATIO: f32 = 0.12;

/// Height of the type bar as a fraction of card width.
pub const TYPE_BAR_HEIGHT_RATIO: f32 = 0.10;

/// Height of the art as a fraction of card width.
pub const ART_HEIGHT_RATIO: f32 = 0.62;

/// Name font size as a fraction of card width.
pub const NAME_TEXT_RATIO: f32 = 0.075;

/// Type line font size as a fraction of card width.
pub const TYPE_TEXT_RATIO: f32 = 0.06;

/// Rules text font size as a fraction of card width.
pub const RULES_TEXT_RATIO: f32 = 0.058;

/// Power/toughness font size as a fraction of card width.
pub const PT_TEXT_RATIO: f32 = 0.08;

/// Width of the power/toughness box as a fraction of card width.
pub const PT_WIDTH_RATIO: f32 = 0.26;

/// Height of the power/toughness box as a fraction of card width.
pub const PT_HEIGHT_RATIO: f32 = 0.12;

/// Corner radius of the power/toughness box as a fraction of card width.
pub const PT_RADIUS_RATIO: f32 = 0.03;

/// Gap between the power/toughness box's bottom and the frame's inner bottom, as a fraction of card
/// width.
pub const PT_BOTTOM_INSET_RATIO: f32 = 0.02;

/// Padding of the rules text box as a fraction of card width.
pub const TEXT_PADDING_RATIO: f32 = 0.04;

/// Corner radius of the rules text box (4px at the reference size).
pub const TEXT_RADIUS: f32 = 4.0;

/// Diameter of a mana symbol circle in the name bar as a fraction of card width.
pub const MANA_ICON_RATIO: f32 = 0.085;

/// Diameter of a mana symbol on a floating cost plate as a fraction of card width.
pub const COST_PLATE_ICON_RATIO: f32 = 0.11;

/// Diameter of an inline mana symbol in the rules text as a fraction of card width.
pub const RULES_ICON_RATIO: f32 = 0.050;

/// Font size of the counter badge as a fraction of card width.
pub const COUNTER_TEXT_RATIO: f32 = 0.055;

/// Dark counter plate (RRGGBBAA, 85%).
pub const COUNTER_PLATE: u32 = 0x1418_1cd9;

/// Dark plate behind a hand card's floating cost icons (RRGGBBAA, 85%).
pub const COST_PLATE: u32 = 0x1418_1cd9;

/// Padding of the floating cost plate (3px at the reference size).
pub const COST_PLATE_PADDING_RATIO: f32 = 3.0 / CARD_REFERENCE_WIDTH;

/// Left inset of the floating cost plate as a fraction of card width.
pub const COST_PLATE_LEFT_RATIO: f32 = 0.04;

/// Gap between the cost plate's bottom edge and the card frame's top edge.
pub const COST_PLATE_ABOVE_GAP: f32 = 2.0;

/// Colour of buffed power/toughness numbers.
pub const BUFFED_TEXT: u32 = 0x001f_6fd1;

/// Colour of weakened power/toughness numbers.
pub const WEAKENED_TEXT: u32 = 0x00c0_392b;

/// Frame tint of a white card.
pub const WHITE_TINT: u32 = 0x00e8_e0c8;

/// Frame tint of a blue card.
pub const BLUE_TINT: u32 = 0x003a_7bd5;

/// Frame tint of a black card.
pub const BLACK_TINT: u32 = 0x006b_5a6e;

/// Frame tint of a red card.
pub const RED_TINT: u32 = 0x00d2_553a;

/// Frame tint of a green card.
pub const GREEN_TINT: u32 = 0x003f_8f4e;

/// Frame tint of a multicolour card.
pub const GOLD_TINT: u32 = 0x00c9_a24a;

/// Frame tint of a colourless card or land.
pub const NEUTRAL_TINT: u32 = 0x009a_9a9a;

/// Circle colour of a white mana symbol.
pub const MANA_WHITE: u32 = 0x00f8_f6d8;

/// Circle colour of a blue mana symbol.
pub const MANA_BLUE: u32 = 0x00a9_d7f2;

/// Circle colour of a black mana symbol.
pub const MANA_BLACK: u32 = 0x00ba_b1ab;

/// Circle colour of a red mana symbol.
pub const MANA_RED: u32 = 0x00f3_a083;

/// Circle colour of a green mana symbol.
pub const MANA_GREEN: u32 = 0x009b_d3ae;

/// Circle colour of generic, colorless and variable mana symbols.
pub const MANA_GENERIC: u32 = 0x00cb_c2bf;

/// Directory of the committed Scryfall symbol SVGs.
pub const SYMBOL_ASSET_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/symbols/");
