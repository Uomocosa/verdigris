use crate::testing::prelude::*;

pub const LLANOWAR_ELVES: Card = Card {
    name: TestCardName("Llanowar Elves"),
    definition: || {
        card! {
            cards::creature("Llanowar Elves", cost![G], pt!(1, 1));
            tap_add(cards::ManaType::from(cards::Color::Green)),
        }
    },
};
