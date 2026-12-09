use crate::prelude::*;
pub const LYMPH_SLIVER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Lymph Sliver",
    definition: || {
        card! {
            cards::creature("Lymph Sliver", cost![4, W], pt!(3, 3)).subtype(SLIVER);
            all(creature() & subtype(SLIVER)).gain(absorb(1)),
        }
    },
};
// no test_usage necessary
