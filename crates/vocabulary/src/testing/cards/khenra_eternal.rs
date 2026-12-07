use crate::prelude::*;
pub const KHENRA_ETERNAL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Khenra Eternal",
    definition: || {
        card! {
            cards::creature("Khenra Eternal", cost![1, B], pt!(2, 2))
                .subtype(ZOMBIE)
                .subtype(JACKAL)
                .subtype(WARRIOR);
            afflict(1),
        }
    },
};
// no test_usage necessary
