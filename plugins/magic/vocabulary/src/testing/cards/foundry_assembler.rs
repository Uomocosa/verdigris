use crate::keywords;
use crate::prelude::*;
pub const FOUNDRY_ASSEMBLER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Foundry Assembler",
    definition: || {
        card! {
            cards::artifact_creature("Foundry Assembler", cost![5], pt!(3, 3))
                .subtype(terms::SubtypeId("205.3m/assembly-worker"));
            keywords::improvise(),
        }
    },
};
// no test_usage necessary
