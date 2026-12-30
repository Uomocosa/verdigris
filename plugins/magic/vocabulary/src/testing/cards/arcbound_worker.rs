use crate::prelude::*;
pub const ARCBOUND_WORKER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Arcbound Worker",
    definition: || {
        card! {
            cards::artifact_creature("Arcbound Worker", cost![1], pt!(0, 0))
                .subtype(CONSTRUCT);
            modular(1),
        }
    },
};
// no test_usage necessary
