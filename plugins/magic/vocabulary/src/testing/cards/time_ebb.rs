use crate::prelude::*;
pub const TIME_EBB: testing::ReferenceCard = testing::ReferenceCard {
    name: "Time Ebb",
    definition: || {
        cards::sorcery("Time Ebb", cost![2, U])
            .spell(put(target(1, creature())).on_top_of(LIBRARY.of(OWNER)))
    },
};
// no test_usage necessary
