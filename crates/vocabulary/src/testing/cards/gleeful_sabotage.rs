use crate::keywords;
use crate::prelude::*;
pub const GLEEFUL_SABOTAGE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gleeful Sabotage",
    definition: || {
        cards::sorcery("Gleeful Sabotage", cost![1, G])
            .keyword(keywords::conspire())
            .spell(destroy(target(1, artifact() | enchantment())))
    },
};
// no test_usage necessary
