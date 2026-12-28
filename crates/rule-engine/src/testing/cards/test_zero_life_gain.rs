use crate::testing::prelude::*;

pub const TEST_ZERO_LIFE_GAIN: Card = Card {
    name: TestCardName("Test Zero Life Gain"),
    definition: || cards::sorcery("Test Zero Life Gain", cost![W]).spell(YOU.gain_life(0)),
};
