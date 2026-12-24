use crate::prelude::*;
pub const GIRDER_GOONS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Girder Goons",
    definition: || {
        card! {
            cards::creature("Girder Goons", cost![4, B], pt!(4, 4)).subtype(OGRE).subtype(WARRIOR);
            when(THIS.provided(DIE), |_| creates(1, testing::tokens::ROGUE_TOKEN.definition).tapped()),
            blitz(cost![3, B])
        }
    },
};
// no test_usage necessary
