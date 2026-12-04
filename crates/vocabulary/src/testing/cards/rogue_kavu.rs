use crate::prelude::*;
pub const ROGUE_KAVU: testing::ReferenceCard = testing::ReferenceCard {
    name: "Rogue Kavu",
    definition: || {
        card! {
            cards::creature("Rogue Kavu", cost![1, R], pt!(1, 1));
            whenever(THIS.provided(ATTACKS_ALONE), |_| THIS.get(pt!(+2, +0)).until_end_of_turn()),
        }
    },
};
// no test_usage necessary
