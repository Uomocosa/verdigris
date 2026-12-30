use crate::prelude::*;
pub const WEI_ELITE_COMPANIONS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Wei Elite Companions",
    definition: || {
        card! {
            cards::creature("Wei Elite Companions", cost![4, B], pt!(3, 3));
            horsemanship(),
        }
    },
};
// no test_usage necessary
