use crate::prelude::*;
pub const YOUNG_WOLF: testing::ReferenceCard = testing::ReferenceCard {
    name: "Young Wolf",
    definition: || {
        card! {
            cards::creature("Young Wolf", cost![G], pt!(1, 1)).subtype(WOLF);
            undying(),
        }
    },
};
// no test_usage necessary
