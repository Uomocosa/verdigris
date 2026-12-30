use crate::prelude::*;
pub const GORE_HOUSE_CHAINWALKER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gore-House Chainwalker",
    definition: || {
        card! {
            cards::creature("Gore-House Chainwalker", cost![1, R], pt!(3, 2))
                .subtype(HUMAN)
                .subtype(WARRIOR);
            unleash(),
        }
    },
};
// no test_usage necessary
