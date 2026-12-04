use crate::prelude::*;
pub const CHUB_TOAD: testing::ReferenceCard = testing::ReferenceCard {
    name: "Chub Toad",
    definition: || {
        card! {
            cards::creature("Chub Toad", cost![2, G], pt!(1, 1));
            whenever(THIS.provided(BLOCKS | BECOMES_BLOCKED), |_| THIS.get(pt!(3, 3))),
        }
    },
};
// no test_usage necessary
