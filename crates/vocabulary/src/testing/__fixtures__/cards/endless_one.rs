use crate::card_text::cards;
use crate::cost;
use crate::pt;
use crate::testing;

pub const ENDLESS_ONE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Endless One",
    definition: || cards::creature("Endless One", cost![X], pt!(0, 0)),
};
