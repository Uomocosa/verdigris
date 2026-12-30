use crate::prelude::*;
pub const TUNDRA: testing::ReferenceCard = testing::ReferenceCard {
    name: "Tundra",
    definition: || cards::land("Tundra", [logic::LandType::Plains, logic::LandType::Island]),
};
// no test_usage necessary
