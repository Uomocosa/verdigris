use crate::prelude::*;
pub const GAINSAY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gainsay",
    definition: || {
        cards::instant("Gainsay", cost![1, U]).spell(counter(target(1, spell() & blue())))
    },
};
// no test_usage necessary
