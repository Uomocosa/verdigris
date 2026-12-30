use crate::prelude::*;
pub const ROT_TIDE_GARGANTUA: testing::ReferenceCard = testing::ReferenceCard {
    name: "Rot-Tide Gargantua",
    definition: || {
        card! {
            cards::creature("Rot-Tide Gargantua", cost![3, B, B], pt!(5, 4))
                .subtype(ZOMBIE)
                .subtype(terms::SubtypeId("205.3m/kraken"));
            exploit(),
            when(THIS.provided(EXPLOITS_A_CREATURE), |_| {
                each(OPPONENT).sacrifice(one(creature()))
            }),
        }
    },
};
// no test_usage necessary
