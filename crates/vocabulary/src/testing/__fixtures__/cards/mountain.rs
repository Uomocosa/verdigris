use crate::cards;
use crate::testing;

pub const MOUNTAIN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Mountain",
    definition: || {
        cards::land("Mountain", [cards::LandType::Mountain]).supertype(cards::Supertype::Basic)
    },
};
