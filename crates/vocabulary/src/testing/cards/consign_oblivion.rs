use crate::prelude::*;

pub const CONSIGN_OBLIVION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Consign",
    definition: || {
        cards::split(
            card! {
                cards::instant("Consign", cost![1, U])
                    .spell(put(target(1, permanent() & !land())).into(HAND.of(OWNER)));
            },
            card! {
                cards::sorcery("Oblivion", cost![4, B])
                    .spell(target(1, player() & controlled_by(OPPONENT)).discard(2));
                aftermath(),
            },
        )
    },
};
// no test_usage necessary
