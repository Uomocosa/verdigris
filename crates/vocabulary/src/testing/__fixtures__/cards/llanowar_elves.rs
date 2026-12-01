use crate::card;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::logic;
use crate::pt;
use crate::terms;
use crate::testing;

pub const LLANOWAR_ELVES: testing::ReferenceCard = testing::ReferenceCard {
    name: "Llanowar Elves",
    definition: || {
        card! {
            cards::creature("Llanowar Elves", cost![G], pt!(1, 1));
            card_text::tap_add(logic::ManaType::from(terms::Color::Green)),
        }
    },
};
