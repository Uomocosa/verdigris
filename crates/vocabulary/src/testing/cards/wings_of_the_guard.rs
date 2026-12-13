use crate::prelude::*;
pub const WINGS_OF_THE_GUARD: testing::ReferenceCard = testing::ReferenceCard {
    name: "Wings of the Guard",
    definition: || {
        card! {
            cards::creature("Wings of the Guard", cost![W], pt!(1, 1)).subtype(BIRD);
            keywords::flying(),
            keywords::melee(),
        }
    },
};
// no test_usage necessary
