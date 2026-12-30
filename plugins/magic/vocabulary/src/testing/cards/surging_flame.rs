use crate::keywords;
use crate::prelude::*;
use crate::testing;

pub const SURGING_FLAME: testing::ReferenceCard = testing::ReferenceCard {
    name: "Surging Flame",
    definition: || {
        cards::instant("Surging Flame", cost![1, R])
            .keyword(keywords::ripple(4))
            .spell(THIS.deal(damage(2)).to(target(1, any_target())))
    },
};
// no test_usage necessary
