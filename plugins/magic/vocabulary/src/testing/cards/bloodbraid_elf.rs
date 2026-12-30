use crate::keywords;
use crate::prelude::*;
use crate::testing;

pub const BLOODBRAID_ELF: testing::ReferenceCard = testing::ReferenceCard {
    name: "Bloodbraid Elf",
    definition: || {
        cards::creature("Bloodbraid Elf", cost![2, R, G], pt!(3, 2))
            .subtype(ELF)
            .subtype(BERSERKER)
            .keyword(keywords::haste())
            .keyword(keywords::cascade())
    },
};
// no test_usage necessary
