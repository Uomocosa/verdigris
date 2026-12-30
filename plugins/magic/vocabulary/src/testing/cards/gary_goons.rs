use crate::prelude::*;
pub const GARY_GOONS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gary Goons",
    definition: || {
        card! {
            cards::creature("Gary Goons", cost![4, B], pt!(4, 4)).subtype(OGRE).subtype(WARRIOR);
            blitz(cost![3, B]),
            blitz(cost![1, B])
        }
    },
};
// no test_usage necessary
