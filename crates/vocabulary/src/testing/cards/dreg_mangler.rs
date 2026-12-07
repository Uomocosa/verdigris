use crate::prelude::*;

pub const DREG_MANGLER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Dreg Mangler",
    definition: || {
        card! {
            cards::creature("Dreg Mangler", cost![1, B, G], pt!(3, 3))
                .subtype(PLANT)
                .subtype(ZOMBIE);
            haste(),
            scavenge(cost![3, B, G]),
        }
    },
};
// no test_usage necessary
