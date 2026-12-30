use crate::prelude::*;
pub const DISPEL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Dispel",
    definition: || cards::instant("Dispel", cost![U]).spell(counter(target(1, spell() & INSTANT))),
};
// no test_usage necessary
