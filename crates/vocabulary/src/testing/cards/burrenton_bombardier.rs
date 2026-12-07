use crate::prelude::*;
pub const BURRENTON_BOMBARDIER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Burrenton Bombardier",
    definition: || {
        card! {
            cards::creature("Burrenton Bombardier", cost![2, W], pt!(2, 2))
                .subtype(KITHKIN)
                .subtype(SOLDIER);
            flying(),
            reinforce(2, cost![2, W]),
        }
    },
};
// no test_usage necessary
