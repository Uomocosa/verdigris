use crate::prelude::*;
pub const DISOWNED_ANCESTOR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Disowned Ancestor",
    definition: || {
        card! {
            cards::creature("Disowned Ancestor", cost![B], pt!(0, 4))
                .subtype(SPIRIT)
                .subtype(WARRIOR);
            outlast(cost![1, B]),
        }
    },
};
// no test_usage necessary
