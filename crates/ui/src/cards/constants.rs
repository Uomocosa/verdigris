/// Reference card width; every card measurement scales with `width / 190`.
pub const CARD_REFERENCE_WIDTH: f32 = 190.0;

/// Width of the enlarged card in the inspect panel.
pub const INSPECT_CARD_WIDTH: f32 = 300.0;

/// Width of a card drawn for a stack zone.
pub const STACK_CARD_WIDTH: f32 = 120.0;

/// Dark plate behind a hand card's floating cost icons (RRGGBBAA, 85%).
pub const COST_PLATE: u32 = 0x1418_1cd9;

/// Padding of the floating cost plate (3px at the reference size).
pub const COST_PLATE_PADDING_RATIO: f32 = 3.0 / CARD_REFERENCE_WIDTH;

/// Left inset of the floating cost plate as a fraction of card width.
pub const COST_PLATE_LEFT_RATIO: f32 = 0.04;

/// Gap between the cost plate's bottom edge and the card frame's top edge.
pub const COST_PLATE_ABOVE_GAP: f32 = 2.0;

/// Diameter of a mana symbol on a floating cost plate as a fraction of card width.
pub const COST_PLATE_ICON_RATIO: f32 = 0.11;

/// Dark ink for mana-symbol fallback text.
pub const INK: u32 = 0x001a_1a1a;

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
