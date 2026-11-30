use crate::abilities;
use crate::card;
use crate::cards;
use crate::cost;
use crate::pt;
use crate::testing;

pub const LLANOWAR_ELVES: testing::ReferenceCard = testing::ReferenceCard {
    name: "Llanowar Elves",
    definition: || {
        card! {
            cards::creature("Llanowar Elves", cost![G], pt!(1, 1));
            abilities::tap_add(cards::ManaType::from(cards::Color::Green)),
        }
    },
};
