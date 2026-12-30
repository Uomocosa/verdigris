use crate::prelude::*;
pub const MURDER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Murder",
    definition: || cards::instant("Murder", cost![1, B, B]).spell(destroy(target(1, creature()))),
};
// no test_usage necessary
