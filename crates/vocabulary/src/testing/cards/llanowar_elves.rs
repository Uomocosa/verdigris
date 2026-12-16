use crate::prelude::*;
pub const LLANOWAR_ELVES: testing::ReferenceCard = testing::ReferenceCard {
    name: "Llanowar Elves",
    definition: || {
        card! {
            cards::creature("Llanowar Elves", cost![G], pt!(1, 1))
                .subtype(ELF)
                .subtype(DRUID);
            tap_add(logic::ManaType::from(terms::Color::Green)),
        }
    },
};
// no test_usage necessary
