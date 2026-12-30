use crate::prelude::*;
pub const FORKED_BRANCH_GARAMI: testing::ReferenceCard = testing::ReferenceCard {
    name: "Forked-Branch Garami",
    definition: || {
        card! {
            cards::creature("Forked-Branch Garami", cost![3, G, G], pt!(4, 4))
                .subtype(SPIRIT);
            soulshift(4),
            soulshift(4),
        }
    },
};
// no test_usage necessary
