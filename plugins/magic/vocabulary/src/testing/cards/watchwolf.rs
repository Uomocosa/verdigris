use crate::prelude::*;
pub const WATCHWOLF: testing::ReferenceCard = testing::ReferenceCard {
    name: "Watchwolf",
    definition: || cards::creature("Watchwolf", cost![G, W], pt!(3, 3)),
};
// no test_usage necessary
