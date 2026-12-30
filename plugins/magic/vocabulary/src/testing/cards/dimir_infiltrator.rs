use crate::prelude::*;

pub const DIMIR_INFILTRATOR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Dimir Infiltrator",
    definition: || {
        card! {
            cards::creature("Dimir Infiltrator", cost![U, B], pt!(1, 3)).subtype(SPIRIT);
            this().cant::<DeclareBlocker>(THIS.cant_be(blocked())),
            transmute(cost![1, U, B])
        }
    },
};
// no test_usage necessary
