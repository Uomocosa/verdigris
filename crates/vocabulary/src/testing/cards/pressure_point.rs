use crate::prelude::*;
pub const PRESSURE_POINT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Pressure Point",
    definition: || {
        cards::instant("Pressure Point", cost![1, W])
            .spell(target(1, creature()).tap() & YOU.draw(1))
    },
};
// no test_usage necessary
