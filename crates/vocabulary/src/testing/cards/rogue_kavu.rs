use crate::prelude::*;
pub const ROGUE_KAVU: testing::ReferenceCard = testing::ReferenceCard {
    name: "Rogue Kavu",
    definition: || {
        card! {
            cards::creature("Rogue Kavu", cost![1, R], pt!(1, 1));
            whenever(THIS.provided(ATTACKS_ALONE), |_| THIS.get(pt!(+2, +0))),
        }
    },
};
// no test_usage necessary
