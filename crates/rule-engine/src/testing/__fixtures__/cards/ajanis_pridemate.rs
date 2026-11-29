use crate::testing::prelude::*;

pub const AJANIS_PRIDEMATE: Card = Card {
    name: TestCardName("Ajani's Pridemate"),
    definition: || {
        card! {
            cards::creature("Ajani's Pridemate", cost![1, W], pt!(2, 2))
                .subtype(cards::CAT)
                .subtype(cards::SOLDIER);
            whenever(YOU.gains_life(), THIS.get(1 * PLUS_ONE_PLUS_ONE)),
        }
    },
};
