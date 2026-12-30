use crate::prelude::*;
pub const TOPAN_FREEBLADE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Topan Freeblade",
    definition: || {
        card! {
            cards::creature("Topan Freeblade", cost![1, W], pt!(2, 2))
                .subtype(HUMAN)
                .subtype(SOLDIER);
            vigilance(),
            renown(1),
        }
    },
};
// no test_usage necessary
