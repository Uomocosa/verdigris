use crate::keywords;
use crate::prelude::*;
pub const CAPSIZE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Capsize",
    definition: || {
        cards::instant("Capsize", cost![1, U, U])
            .keyword(keywords::buyback(cost![3]))
            .spell(put(target(1, permanent())).into(HAND.of(OWNER)))
    },
};
// no test_usage necessary
