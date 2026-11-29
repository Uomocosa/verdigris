use crate::cards;
use crate::testing;

pub const FOREST: testing::ReferenceCard = testing::ReferenceCard {
    name: "Forest",
    definition: || {
        cards::land("Forest", [cards::LandType::Forest]).supertype(cards::Supertype::Basic)
    },
};
