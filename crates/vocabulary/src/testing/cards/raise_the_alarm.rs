use crate::prelude::*;
pub const SOLDIER_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Soldier Token",
    definition: || cards::token([WHITE]).creature(pt!(1, 1)).subtype(SOLDIER),
};

pub const RAISE_THE_ALARM: testing::ReferenceCard = testing::ReferenceCard {
    name: "Raise the Alarm",
    definition: || {
        cards::instant("Raise the Alarm", cost![1, W])
            .spell(creates(2, SOLDIER_TOKEN.definition.into()))
    },
};
// no test_usage necessary
