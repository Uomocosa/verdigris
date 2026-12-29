use crate::keywords;
use crate::prelude::*;
pub const PREYS_VENGEANCE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Prey's Vengeance",
    definition: || {
        cards::instant("Prey's Vengeance", cost![G])
            .spell(target(1, creature()).get(pt!(2, 2)).until_end_of_turn())
            .keyword(keywords::rebound())
    },
};
// no test_usage necessary
