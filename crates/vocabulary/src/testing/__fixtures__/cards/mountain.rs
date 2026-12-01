use crate::card_text::cards;
use crate::logic;
use crate::terms;
use crate::testing;

pub const MOUNTAIN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Mountain",
    definition: || {
        cards::land("Mountain", [logic::LandType::Mountain]).supertype(terms::Supertype::Basic)
    },
};
