use crate::cards;
use crate::cost;
use crate::effects;
use crate::rules;
use crate::testing;

pub const DIABOLIC_EDICT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Diabolic Edict",
    definition: || {
        cards::sorcery("Diabolic Edict", cost![1, B])
            .spell(effects::target(1, rules::PLAYER).sacrifice(1))
    },
};
