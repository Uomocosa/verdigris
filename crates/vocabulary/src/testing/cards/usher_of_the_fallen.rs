use crate::prelude::*;
use crate::testing;

pub const USHER_OF_THE_FALLEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Usher of the Fallen",
    definition: || {
        card! {
            cards::creature("Usher of the Fallen", cost![W], pt!(2, 1))
                .subtype(SPIRIT)
                .subtype(WARRIOR);
            boast(
                cost![1, W],
                creates(1, testing::tokens::HUMAN_WARRIOR_TOKEN.definition).into(),
            ),
        }
    },
};
// no test_usage necessary
