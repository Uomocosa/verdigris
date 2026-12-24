use crate::prelude::*;
pub const DIABOLIC_EDICT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Diabolic Edict",
    definition: || {
        cards::sorcery("Diabolic Edict", cost![1, B])
            .spell(target(1, PLAYER).sacrifice(one(creature())))
    },
};
// no test_usage necessary
