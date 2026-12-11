use crate::testing::prelude::*;

pub const TOMAKUL_HONOR_GUARD: Card = Card {
    name: TestCardName("Tomakul Honor Guard"),
    definition: || {
        card! {
            cards::creature("Tomakul Honor Guard", cost![1, G], pt!(3, 1))
                .subtype(cards::HUMAN)
                .subtype(cards::SOLDIER);
            ward(cost![2]),
        }
    },
};
