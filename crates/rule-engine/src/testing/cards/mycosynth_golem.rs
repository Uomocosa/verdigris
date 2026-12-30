use crate::testing::prelude::*;

pub const MYCOSYNTH_GOLEM: Card = Card {
    name: TestCardName("Mycosynth Golem"),
    definition: || {
        card! {
            cards::artifact_creature("Mycosynth Golem", cost![11], pt!(4, 5))
                .subtype(cards::SubtypeId("205.3m/golem"));
            magic_vocabulary::keywords::affinity_for(magic_vocabulary::card_text::card_type(
                magic_vocabulary::ARTIFACT,
            )),
            all(
                spell() & CREATURE
                    & magic_vocabulary::ARTIFACT
                    & controlled_by(YOU),
            )
            .gain(
                magic_vocabulary::keywords::affinity_for(magic_vocabulary::card_text::card_type(
                    magic_vocabulary::ARTIFACT,
                )),
            ),
        }
    },
};
