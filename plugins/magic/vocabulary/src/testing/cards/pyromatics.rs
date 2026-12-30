use crate::keywords;
use crate::prelude::*;
pub const PYROMATICS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Pyromatics",
    definition: || {
        cards::instant("Pyromatics", cost![1, R])
            .keyword(keywords::replicate(cost![1, R]))
            .spell(THIS.deal(damage(1)).to(target(1, any_target())))
    },
};
// no test_usage necessary
