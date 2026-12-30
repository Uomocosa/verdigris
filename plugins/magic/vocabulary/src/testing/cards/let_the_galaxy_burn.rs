use crate::keywords;
use crate::prelude::*;
use crate::testing;

pub const LET_THE_GALAXY_BURN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Let the Galaxy Burn",
    definition: || {
        card! {
            cards::sorcery("Let the Galaxy Burn", cost![X, 5, R]);
            keywords::cascade(),
        }
    },
};
// no test_usage necessary
