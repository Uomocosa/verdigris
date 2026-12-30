use crate::prelude::*;
pub const GLACIAL_STALKER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Glacial Stalker",
    definition: || {
        card! {
            cards::creature("Glacial Stalker", cost![5, U], pt!(4, 5)).subtype(ELEMENTAL);
            morph(cost![4, U]),
        }
    },
};
// no test_usage necessary
