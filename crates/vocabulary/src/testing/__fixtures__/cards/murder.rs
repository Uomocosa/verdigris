use crate::cards;
use crate::cost;
use crate::creature;
use crate::effects;
use crate::testing;

pub const MURDER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Murder",
    definition: || {
        cards::instant("Murder", cost![1, B, B])
            .spell(effects::destroy(effects::target(1, creature())))
    },
};
