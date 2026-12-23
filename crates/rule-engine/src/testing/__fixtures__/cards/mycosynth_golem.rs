use crate::testing::prelude::*;

pub const MYCOSYNTH_GOLEM: Card = Card {
    name: TestCardName("Mycosynth Golem"),
    definition: || {
        card! {
            cards::artifact_creature("Mycosynth Golem", cost![11], pt!(4, 5))
                .subtype(cards::SubtypeId("205.3m/golem"));
            vocabulary::keywords::affinity_for(vocabulary::card_text::artifact()),
            all(creature_spell() & artifact() & controlled_by(YOU))
                .gain(vocabulary::keywords::affinity_for(vocabulary::card_text::artifact())),
        }
    },
};
