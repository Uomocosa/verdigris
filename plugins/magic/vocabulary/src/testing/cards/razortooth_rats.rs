use crate::prelude::*;
pub const RAZORTOOTH_RATS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Razortooth Rats",
    definition: || {
        card! {
            cards::creature("Razortooth Rats", cost![2, B], pt!(2, 1));
            fear(),
        }
    },
};
// no test_usage necessary
