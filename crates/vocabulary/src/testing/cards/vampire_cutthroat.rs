use crate::prelude::*;
pub const VAMPIRE_CUTTHROAT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Vampire Cutthroat",
    definition: || {
        card! {
            cards::creature("Vampire Cutthroat", cost![B], pt!(1, 1));
            skulk(),
            lifelink(),
        }
    },
};
// no test_usage necessary
