use crate::keywords;
use crate::prelude::*;
pub const ELECTROS_BOLT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Electro's Bolt",
    definition: || {
        cards::sorcery("Electro's Bolt", cost![2, R])
            .spell(THIS.deal(damage(4)).to(target(1, creature())))
            .keyword(keywords::mayhem(cost![1, R]))
    },
};
// no test_usage necessary
