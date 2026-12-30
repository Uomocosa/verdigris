use crate::prelude;
use crate::testing;

pub const DECAYED_ZOMBIE_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Zombie Token",
    definition: || {
        let token = prelude::cards::token([prelude::BLACK])
            .creature(prelude::pt!(2, 2))
            .subtype(prelude::ZOMBIE);
        prelude::card! {
            prelude::logic::CardDefinition::Single(prelude::logic::CardFace {
                name: "Zombie Token".into(),
                ..token.front().clone()
            });
            crate::keywords::decayed(),
        }
    },
};
// no test_usage necessary
