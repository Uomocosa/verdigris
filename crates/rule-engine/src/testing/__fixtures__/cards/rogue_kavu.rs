use crate::testing::prelude::*;

pub const ROGUE_KAVU: Card = Card {
    name: TestCardName("Rogue Kavu"),
    definition: || {
        card! {
            cards::creature("Rogue Kavu", cost![1, R], pt!(1, 1));
            whenever(THIS.attacks_alone(), THIS.get(pt!(+2, +0))),
        }
    },
};
