use crate::prelude::*;
pub const SIGILED_SENTINEL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Sigiled Sentinel",
    definition: || {
        card! {
            cards::creature("Sigiled Sentinel", cost![2, W], pt!(2, 2)).subtype(HUMAN).subtype(KNIGHT);
            backup(1),
            vigilance(),
        }
    },
};
// no test_usage necessary
