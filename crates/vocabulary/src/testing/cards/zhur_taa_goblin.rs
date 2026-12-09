use crate::prelude::*;
pub const ZHUR_TAA_GOBLIN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Zhur-Taa Goblin",
    definition: || {
        card! {
            cards::creature("Zhur-Taa Goblin", cost![R, G], pt!(2, 2))
                .subtype(GOBLIN);
            riot(),
        }
    },
};
// no test_usage necessary
