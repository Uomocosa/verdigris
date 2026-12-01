use crate::card_text::cards;
use crate::logic;
use crate::terms;
use crate::testing;

pub const FOREST: testing::ReferenceCard = testing::ReferenceCard {
    name: "Forest",
    definition: || {
        cards::land("Forest", [logic::LandType::Forest]).supertype(terms::Supertype::Basic)
    },
};
