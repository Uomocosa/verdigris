use crate::testing::prelude::*;

pub const FROGMITE: Card = Card {
    name: TestCardName("Frogmite"),
    definition: || {
        card! {
            cards::artifact_creature("Frogmite", cost![4], pt!(2, 2))
                .subtype(cards::SubtypeId("205.3m/frog"));
            vocabulary::keywords::affinity_for(vocabulary::card_text::card_type(vocabulary::ARTIFACT)),
        }
    },
};
