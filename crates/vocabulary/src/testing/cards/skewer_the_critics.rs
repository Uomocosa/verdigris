use crate::keywords;
use crate::prelude::*;
pub const SKEWER_THE_CRITICS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Skewer the Critics",
    definition: || {
        cards::sorcery("Skewer the Critics", cost![2, R])
            .keyword(keywords::spectacle(cost![R]))
            .spell(THIS.deal(damage(3)).to(target(1, any_target())))
    },
};
// no test_usage necessary
