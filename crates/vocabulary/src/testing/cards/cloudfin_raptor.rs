use crate::prelude::*;
pub const CLOUDFIN_RAPTOR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Cloudfin Raptor",
    definition: || {
        card! {
            cards::creature("Cloudfin Raptor", cost![U], pt!(0, 1))
                .subtype(BIRD)
                .subtype(MUTANT);
            flying(),
            evolve(),
        }
    },
};
// no test_usage necessary
