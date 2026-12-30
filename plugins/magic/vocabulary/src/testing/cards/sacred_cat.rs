use crate::prelude::*;

pub const SACRED_CAT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Sacred Cat",
    definition: || {
        card! {
            cards::creature("Sacred Cat", cost![W], pt!(1, 1)).subtype(CAT);
            lifelink(),
            embalm(cost![W]),
        }
    },
};
// no test_usage necessary
