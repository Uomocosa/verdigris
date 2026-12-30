use crate::prelude::*;
pub const WANING_WURM: testing::ReferenceCard = testing::ReferenceCard {
    name: "Waning Wurm",
    definition: || {
        card! {
            cards::creature("Waning Wurm", cost![3, B], pt!(7, 6))
                .subtype(ZOMBIE)
                .subtype(WURM);
            vanishing(2),
        }
    },
};
// no test_usage necessary
