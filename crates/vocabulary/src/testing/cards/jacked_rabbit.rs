use crate::prelude::*;
pub const JACKED_RABBIT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Jacked Rabbit",
    definition: || {
        card! {
            cards::creature("Jacked Rabbit", cost![X, 1, W], pt!(1, 2))
                .subtype(RABBIT)
                .subtype(WARRIOR);
            ravenous(),
            when(THIS.provided(ATTACK), |_| creates(
                power().of(THIS),
                testing::tokens::RABBIT_TOKEN.definition
            )),
        }
    },
};
// no test_usage necessary
