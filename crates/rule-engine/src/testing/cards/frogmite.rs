use crate::testing::prelude::*;

pub const FROGMITE: Card = Card {
    name: TestCardName("Frogmite"),
    definition: || {
        card! {
            cards::artifact_creature("Frogmite", cost![4], pt!(2, 2))
                .subtype(cards::SubtypeId("205.3m/frog"));
            magic_vocabulary::keywords::affinity_for(magic_vocabulary::card_text::card_type(magic_vocabulary::ARTIFACT)),
        }
    },
};
