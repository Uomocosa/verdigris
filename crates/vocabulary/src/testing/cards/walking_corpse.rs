use crate::prelude::*;
pub const WALKING_CORPSE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Walking Corpse",
    definition: || cards::creature("Walking Corpse", cost![1, B], pt!(2, 2)),
};
// no test_usage necessary
