use crate::prelude::*;
pub const CHANGELING_HERO: testing::ReferenceCard = testing::ReferenceCard {
    name: "Changeling Hero",
    definition: || {
        card! {
            cards::creature("Changeling Hero", cost![4, W], pt!(4, 4))
                .subtype(SHAPESHIFTER);
            changeling(),
            champion(creature()),
            lifelink(),
        }
    },
};
// no test_usage necessary
