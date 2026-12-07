use crate::prelude::*;
pub const VIRULENT_SLIVER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Virulent Sliver",
    definition: || {
        card! {
            cards::creature("Virulent Sliver", cost![G], pt!(1, 1)).subtype(SLIVER);
            all(creature() & subtype(SLIVER)).gain(poisonous(1)),
        }
    },
};
// no test_usage necessary
