use crate::keywords;
use crate::prelude::*;

pub const THUNDER_MAGIC: testing::ReferenceCard = testing::ReferenceCard {
    name: "Thunder Magic",
    definition: || {
        cards::instant("Thunder Magic", cost![R]).keyword(keywords::tiered()).spell(choose_tiered(
            [
                (cost![], THIS.deal(damage(2)).to(target(1, creature()))),
                (cost![3], THIS.deal(damage(4)).to(target(1, creature()))),
                (cost![5, R], THIS.deal(damage(8)).to(target(1, creature()))),
            ],
        ))
    },
};
// no test_usage necessary
