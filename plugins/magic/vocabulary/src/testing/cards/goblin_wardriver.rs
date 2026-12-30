use crate::prelude::*;
pub const GOBLIN_WARDRIVER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Goblin Wardriver",
    definition: || {
        card! {
            cards::creature("Goblin Wardriver", cost![R, R], pt!(2, 2))
                .subtype(GOBLIN)
                .subtype(WARRIOR);
            battle_cry(),
        }
    },
};
// no test_usage necessary
