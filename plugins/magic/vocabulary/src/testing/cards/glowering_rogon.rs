use crate::prelude::*;
pub const GLOWERING_ROGON: testing::ReferenceCard = testing::ReferenceCard {
    name: "Glowering Rogon",
    definition: || {
        card! {
            cards::creature("Glowering Rogon", cost![5, G], pt!(4, 4)).subtype(BEAST);
            amplify(1),
        }
    },
};
// no test_usage necessary
