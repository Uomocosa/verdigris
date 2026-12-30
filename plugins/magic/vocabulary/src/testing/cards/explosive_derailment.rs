use crate::keywords;
use crate::prelude::*;

pub const EXPLOSIVE_DERAILMENT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Explosive Derailment",
    definition: || {
        cards::instant("Explosive Derailment", cost![R]).keyword(keywords::spree()).spell(
            choose_spree([
                (cost![2], THIS.deal(damage(4)).to(target(1, creature()))),
                (cost![2], destroy(target(1, artifact()))),
            ]),
        )
    },
};
// no test_usage necessary
