use crate::prelude::*;
pub const NEARHEATH_PILGRIM: testing::ReferenceCard = testing::ReferenceCard {
    name: "Nearheath Pilgrim",
    definition: || {
        card! {
            cards::creature("Nearheath Pilgrim", cost![1, W], pt!(2, 1))
                .subtype(HUMAN)
                .subtype(CLERIC);
            soulbond(),
            all(creature() & (logic::Filter::source() | paired_with(THIS)))
                .gain(lifelink())
                .as_long_as(paired().of(THIS)),
        }
    },
};
// no test_usage necessary
