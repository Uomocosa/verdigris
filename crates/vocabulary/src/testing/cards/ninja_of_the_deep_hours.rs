use crate::prelude::*;

pub const NINJA_OF_THE_DEEP_HOURS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ninja of the Deep Hours",
    definition: || {
        card! {
            cards::creature("Ninja of the Deep Hours", cost![3, U], pt!(2, 2))
                .subtype(HUMAN)
                .subtype(NINJA);
            ninjutsu(cost![1, U]),
            whenever(
                THIS.provided(DEAL_COMBAT_DAMAGE & recipient().is_a(player())),
                |_| YOU.may(draw(1)),
            ),
        }
    },
};

// no test_usage necessary
