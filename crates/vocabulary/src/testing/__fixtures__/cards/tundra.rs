use crate::card_text::cards;
use crate::logic;
use crate::testing;

pub const TUNDRA: testing::ReferenceCard = testing::ReferenceCard {
    name: "Tundra",
    definition: || cards::land("Tundra", [logic::LandType::Plains, logic::LandType::Island]),
};
