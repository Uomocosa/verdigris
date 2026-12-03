use crate::prelude::*;
pub const BATTLEGROWTH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Battlegrowth",
    definition: || {
        cards::instant("Battlegrowth", cost![G])
            .spell(target(1, creature()).get(1 * PLUS_ONE_PLUS_ONE))
    },
};
// no test_usage necessary
