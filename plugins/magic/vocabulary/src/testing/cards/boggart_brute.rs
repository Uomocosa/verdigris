use crate::prelude::*;
pub const BOGGART_BRUTE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Boggart Brute",
    definition: || {
        card! {
            cards::creature("Boggart Brute", cost![2, R], pt!(3, 2));
            menace(),
        }
    },
};
// no test_usage necessary
