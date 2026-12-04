use crate::prelude::*;
pub const SPORE_CRAWLER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Spore Crawler",
    definition: || {
        card! {
            cards::creature("Spore Crawler", cost![2, G], pt!(3, 2));
            when(THIS.provided(DIES), |_| draw(1)),
        }
    },
};
// no test_usage necessary
