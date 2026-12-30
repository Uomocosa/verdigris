use crate::prelude::*;

pub const WYRMS_CROSSING_PATROL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Wyrm's Crossing Patrol",
    definition: || {
        card! {
            cards::creature("Wyrm's Crossing Patrol", cost![W], pt!(1, 1))
                .subtype(HUMAN)
                .subtype(SOLDIER);
            myriad(),
        }
    },
};
// no test_usage necessary
