use crate::prelude::*;
pub const KOLAGHAN_SKIRMISHER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Kolaghan Skirmisher",
    definition: || {
        card! {
            cards::creature("Kolaghan Skirmisher", cost![1, B], pt!(2, 2)).subtype(HUMAN).subtype(WARRIOR);
            dash(cost![2, B])
        }
    },
};
// no test_usage necessary
