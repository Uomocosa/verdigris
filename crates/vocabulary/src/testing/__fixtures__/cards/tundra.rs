use crate::cards;
use crate::testing;

pub const TUNDRA: testing::ReferenceCard = testing::ReferenceCard {
    name: "Tundra",
    definition: || cards::land("Tundra", [cards::LandType::Plains, cards::LandType::Island]),
};
