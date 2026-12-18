use crate::prelude::*;
pub const GOBLIN_FREERUNNER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Goblin Freerunner",
    definition: || {
        card! {
            cards::creature("Goblin Freerunner", cost![3, R], pt!(3, 2)).subtype(GOBLIN).subtype(WARRIOR).subtype(ALLY);
            surge(cost![1, R]),
            menace()
        }
    },
};
// no test_usage necessary
