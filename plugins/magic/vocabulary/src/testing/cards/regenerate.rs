use crate::prelude::*;
pub const REGENERATE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Regenerate",
    definition: || {
        cards::instant("Regenerate", cost![1, G]).spell(regenerate(target(1, creature())))
    },
};
// no test_usage necessary
