use crate::PLUS_ONE_PLUS_ONE;
use crate::cards;
use crate::cost;
use crate::effects;
use crate::testing;

pub const BATTLEGROWTH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Battlegrowth",
    definition: || {
        cards::instant("Battlegrowth", cost![G])
            .spell(effects::target(1, effects::creature()).get(1 * PLUS_ONE_PLUS_ONE))
    },
};
