use crate::prelude::*;
pub const BATTLEGROWTH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Battlegrowth",
    definition: || {
        cards::instant("Battlegrowth", cost![G])
            .spell(put_counters(1 * PLUS_ONE_PLUS_ONE).to(target(1, creature())))
    },
};
// no test_usage necessary
