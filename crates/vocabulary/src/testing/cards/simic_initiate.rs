use crate::prelude::*;
pub const SIMIC_INITIATE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Simic Initiate",
    definition: || {
        card! {
            cards::creature("Simic Initiate", cost![G], pt!(0, 0))
                .subtype(HUMAN)
                .subtype(MUTANT);
            keywords::graft(1),
        }
    },
};
// no test_usage necessary
