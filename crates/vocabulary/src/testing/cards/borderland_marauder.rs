use crate::prelude::*;
pub const BORDERLAND_MARAUDER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Borderland Marauder",
    definition: || {
        card! {
            cards::creature("Borderland Marauder", cost![1, R], pt!(1, 2))
                .subtype(HUMAN);
            whenever(THIS.provided(ATTACKS), |_| THIS.get(pt!(+2, +0)).until_end_of_turn()),
        }
    },
};
// no test_usage necessary
