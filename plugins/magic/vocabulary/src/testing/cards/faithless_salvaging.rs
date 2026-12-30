use crate::keywords;
use crate::prelude::*;
pub const FAITHLESS_SALVAGING: testing::ReferenceCard = testing::ReferenceCard {
    name: "Faithless Salvaging",
    definition: || {
        cards::instant("Faithless Salvaging", cost![1, R])
            .spell(YOU.discard(1) & draw(1))
            .keyword(keywords::rebound())
    },
};
// no test_usage necessary
