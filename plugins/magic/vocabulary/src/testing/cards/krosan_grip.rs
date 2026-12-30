use crate::keywords;
use crate::prelude::*;
pub const KROSAN_GRIP: testing::ReferenceCard = testing::ReferenceCard {
    name: "Krosan Grip",
    definition: || {
        cards::instant("Krosan Grip", cost![2, G])
            .spell(destroy(target(1, artifact() | enchantment())))
            .keyword(keywords::split_second())
    },
};
// no test_usage necessary
