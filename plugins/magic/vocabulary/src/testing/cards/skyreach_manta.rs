use crate::prelude::*;
pub const SKYREACH_MANTA: testing::ReferenceCard = testing::ReferenceCard {
    name: "Skyreach Manta",
    definition: || {
        card! {
            cards::creature("Skyreach Manta", cost![5], pt!(0, 0))
                .subtype(terms::SubtypeId("205.3m/fish"));
            sunburst(),
            flying(),
        }
    },
};
// no test_usage necessary
