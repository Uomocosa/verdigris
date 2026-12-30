use crate::prelude::*;
pub const DEVOTED_RETAINER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Devoted Retainer",
    definition: || {
        card! {
            cards::creature("Devoted Retainer", cost![W], pt!(1, 1))
                .subtype(HUMAN)
                .subtype(SAMURAI);
            bushido(1),
        }
    },
};
// no test_usage necessary
