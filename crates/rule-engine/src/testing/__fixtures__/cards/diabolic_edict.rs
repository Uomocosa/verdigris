use crate::testing::prelude::*;

pub const DIABOLIC_EDICT: Card = Card {
    name: TestCardName("Diabolic Edict"),
    definition: || {
        cards::sorcery("Diabolic Edict", cost![1, B]).spell(target(1, PLAYER).sacrifice(1))
    },
};
