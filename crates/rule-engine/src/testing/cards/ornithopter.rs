use crate::testing::prelude::*;

pub const ORNITHOPTER: Card = Card {
    name: TestCardName("Ornithopter"),
    definition: || {
        card! {
            cards::artifact_creature("Ornithopter", cost![0], pt!(0, 2))
                .subtype(cards::SubtypeId("205.3m/thopter"));
            flying(),
        }
    },
};
