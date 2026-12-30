use crate::prelude::*;
pub const AKRASAN_SQUIRE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Akrasan Squire",
    definition: || {
        card! {
            cards::creature("Akrasan Squire", cost![W], pt!(1, 1))
                .subtype(HUMAN)
                .subtype(SOLDIER);
            exalted(),
        }
    },
};
// no test_usage necessary
