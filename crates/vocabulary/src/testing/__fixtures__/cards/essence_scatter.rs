use crate::cards;
use crate::cost;
use crate::creature_spell;
use crate::effects;
use crate::testing;

pub const ESSENCE_SCATTER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Essence Scatter",
    definition: || {
        cards::instant("Essence Scatter", cost![1, U])
            .spell(effects::counter(effects::target(1, creature_spell())))
    },
};
