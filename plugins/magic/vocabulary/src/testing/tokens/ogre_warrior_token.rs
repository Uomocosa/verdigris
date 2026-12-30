use crate::prelude;
use crate::testing;

pub const OGRE_WARRIOR_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ogre Warrior Token",
    definition: || {
        prelude::cards::token([prelude::BLACK])
            .creature(prelude::pt!(4, 3))
            .subtype(prelude::OGRE)
            .subtype(prelude::WARRIOR)
    },
};
// no test_usage necessary
