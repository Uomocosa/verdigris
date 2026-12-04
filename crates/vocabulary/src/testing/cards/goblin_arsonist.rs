use crate::prelude::*;
pub const GOBLIN_ARSONIST: testing::ReferenceCard = testing::ReferenceCard {
    name: "Goblin Arsonist",
    definition: || {
        card! {
            cards::creature("Goblin Arsonist", cost![R], pt!(1, 1))
                .subtype(GOBLIN)
                .subtype(SHAMAN);
            when(THIS.provided(DIES), |_| YOU.may(THIS.deal(damage(1)).to(target(1, any_target())))),
        }
    },
};
// no test_usage necessary
