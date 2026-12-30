use crate::prelude::*;
pub const RED_ELEMENTAL_BLAST: testing::ReferenceCard = testing::ReferenceCard {
    name: "Red Elemental Blast",
    definition: || {
        cards::instant("Red Elemental Blast", cost![R]).spell(choose_one([
            counter(target(1, spell() & blue())),
            destroy(target(1, permanent() & blue())),
        ]))
    },
};
// no test_usage necessary
