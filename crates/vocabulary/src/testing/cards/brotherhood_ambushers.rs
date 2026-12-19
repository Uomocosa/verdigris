use crate::prelude::*;
pub const BROTHERHOOD_AMBUSHERS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Brotherhood Ambushers",
    definition: || {
        card! {
            cards::creature("Brotherhood Ambushers", cost![4, B], pt!(6, 3))
                .subtype(HUMAN)
                .subtype(ASSASSIN);
            freerunning(cost![3, B])
        }
    },
};
// no test_usage necessary
