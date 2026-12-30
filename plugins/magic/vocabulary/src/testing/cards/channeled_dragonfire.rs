use crate::keywords;
use crate::prelude::*;
pub const CHANNELED_DRAGONFIRE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Channeled Dragonfire",
    definition: || {
        cards::sorcery("Channeled Dragonfire", cost![R])
            .spell(THIS.deal(damage(2)).to(target(1, any_target())))
            .keyword(keywords::harmonize(cost![5, R, R]))
    },
};
// no test_usage necessary
