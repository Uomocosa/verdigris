use crate::prelude::*;
use crate::testing;

pub const BEDHEAD_BEASTIE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Bedhead Beastie",
    definition: || {
        card! {
            cards::creature("Bedhead Beastie", cost![4, R, R], pt!(5, 6));
            menace(),
            mountaincycling(cost![2])
        }
    },
};
// no test_usage necessary
