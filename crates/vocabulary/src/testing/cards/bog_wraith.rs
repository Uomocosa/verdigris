use crate::prelude::*;
pub const BOG_WRAITH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Bog Wraith",
    definition: || {
        card! {
            cards::creature("Bog Wraith", cost![3, B], pt!(3, 3));
            swampwalk(),
        }
    },
};
// no test_usage necessary
