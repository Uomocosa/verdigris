use crate::prelude::*;
pub const ARROGANT_WURM: testing::ReferenceCard = testing::ReferenceCard {
    name: "Arrogant Wurm",
    definition: || {
        cards::creature("Arrogant Wurm", cost![3, G, G], pt!(4, 4))
            .subtype(WURM)
            .keyword(trample())
            .keyword(madness(cost![2, G]))
    },
};
// no test_usage necessary
