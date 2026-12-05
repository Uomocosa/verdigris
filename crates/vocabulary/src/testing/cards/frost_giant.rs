use crate::prelude::*;
pub const FROST_GIANT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Frost Giant",
    definition: || {
        card! {
            cards::creature("Frost Giant", cost![3, R, R, R], pt!(4, 4));
            rampage(2),
        }
    },
};
// no test_usage necessary
