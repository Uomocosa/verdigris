use crate::keywords;
use crate::prelude::*;
pub const MTENDA_HERDER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Mtenda Herder",
    definition: || {
        card! {
            cards::creature("Mtenda Herder", cost![W], pt!(1, 1))
                .subtype(HUMAN)
                .subtype(terms::SubtypeId("205.3m/scout"));
            keywords::flanking(),
        }
    },
};
// no test_usage necessary
