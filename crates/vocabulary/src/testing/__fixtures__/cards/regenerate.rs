use crate::cards;
use crate::cost;
use crate::effects;
use crate::testing;

pub const REGENERATE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Regenerate",
    definition: || {
        cards::instant("Regenerate", cost![1, G])
            .spell(effects::regenerate(effects::target(1, effects::creature())))
    },
};
