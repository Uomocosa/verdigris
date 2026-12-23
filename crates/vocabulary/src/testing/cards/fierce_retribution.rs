use crate::keywords;
use crate::prelude::*;
pub const FIERCE_RETRIBUTION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Fierce Retribution",
    definition: || {
        cards::instant("Fierce Retribution", cost![1, W])
            .keyword(keywords::cleave(cost![5, W]))
            .spell(destroy(target(
                1,
                creature() & keywords::bracketed(attacking()),
            )))
    },
};
// no test_usage necessary
