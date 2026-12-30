use crate::keywords;
use crate::prelude::*;
pub const TREASURE_CRUISE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Treasure Cruise",
    definition: || {
        cards::sorcery("Treasure Cruise", cost![7, U]).keyword(keywords::delve()).spell(draw(3))
    },
};
// no test_usage necessary
