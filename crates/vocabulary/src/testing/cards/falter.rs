use crate::prelude::*;

pub const FALTER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Falter",
    definition: || {
        cards::instant("Falter", cost![1, R])
            .spell(all(creature() & !with(flying())).cant(block()).until_end_of_turn())
    },
};
// no test_usage necessary
