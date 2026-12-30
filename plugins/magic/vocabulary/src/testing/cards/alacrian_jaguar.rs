use crate::prelude::*;

pub const ALACRIAN_JAGUAR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Alacrian Jaguar",
    definition: || {
        card! {
            cards::creature("Alacrian Jaguar", cost![4, G], pt!(4, 4))
                .subtype(CAT)
                .subtype(MOUNT);
            vigilance(),
            whenever(THIS.provided(ATTACK & THIS.is(SADDLED)), |_| {
                THIS.get(pt!(+2, +2)).until_end_of_turn()
            }),
            saddle(1),
        }
    },
};
// no test_usage necessary
