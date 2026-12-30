use crate::prelude::*;
pub const FRENZY_SLIVER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Frenzy Sliver",
    definition: || {
        card! {
            cards::creature("Frenzy Sliver", cost![1, B], pt!(1, 1)).subtype(SLIVER);
            all(creature() & SLIVER).gain(frenzy(1)),
        }
    },
};
// no test_usage necessary
