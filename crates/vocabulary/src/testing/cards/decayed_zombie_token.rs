use crate::prelude::*;

pub const DECAYED_ZOMBIE_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Zombie Token",
    definition: || {
        let token = cards::token([BLACK]).creature(pt!(2, 2)).subtype(ZOMBIE);
        card! {
            logic::CardDefinition { name: "Zombie Token".into(), ..token };
            crate::keywords::decayed(),
        }
    },
};
// no test_usage necessary
