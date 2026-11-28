use crate::testing::prelude::*;

pub const EZURIS_ARCHERS: Card = Card {
    name: TestCardName("Ezuri's Archers"),
    definition: || {
        card! {
            cards::creature("Ezuri's Archers", cost![G], pt!(1, 2));
            reach(),
            whenever(THIS.blocks_a_creature_with(flying()), THIS.get(pt!(+3, +0))),
        }
    },
};
