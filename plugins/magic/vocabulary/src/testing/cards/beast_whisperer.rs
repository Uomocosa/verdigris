use crate::prelude::*;
pub const BEAST_WHISPERER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Beast Whisperer",
    definition: || {
        card! {
            cards::creature("Beast Whisperer", cost![2, G, G], pt!(2, 3))
                .subtype(ELF)
                .subtype(DRUID);
            whenever(YOU.cast(spell() & CREATURE), |_| draw(1)),
        }
    },
};
// no test_usage necessary
