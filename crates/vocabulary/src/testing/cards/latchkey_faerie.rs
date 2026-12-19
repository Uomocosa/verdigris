use crate::keywords;
use crate::prelude::*;
pub const LATCHKEY_FAERIE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Latchkey Faerie",
    definition: || {
        card! {
            cards::creature("Latchkey Faerie", cost![3, U], pt!(3, 1))
                .subtype(FAERIE)
                .subtype(ROGUE);
            flying(),
            prowl(cost![2, U]),
            when(THIS.provided(ENTER).if_(keywords::was_prowled()), |_| draw(1))
        }
    },
};
// no test_usage necessary
