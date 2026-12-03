use crate::prelude::*;
pub const TIME_WARP: testing::ReferenceCard = testing::ReferenceCard {
    name: "Time Warp",
    definition: || {
        cards::sorcery("Time Warp", cost![3, U, U]).spell(target(1, PLAYER).takes_an_extra_turn())
    },
};
// no test_usage necessary
