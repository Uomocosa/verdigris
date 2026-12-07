use crate::prelude::*;
use crate::testing;

pub const RAISE_THE_ALARM: testing::ReferenceCard = testing::ReferenceCard {
    name: "Raise the Alarm",
    definition: || {
        cards::instant("Raise the Alarm", cost![1, W])
            .spell(creates(2, testing::tokens::SOLDIER_TOKEN.definition))
    },
};
// no test_usage necessary
