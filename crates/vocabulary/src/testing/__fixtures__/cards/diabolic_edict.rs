use crate::prelude::*;
pub const DIABOLIC_EDICT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Diabolic Edict",
    definition: || {
        cards::sorcery("Diabolic Edict", cost![1, B])
            .spell(card_text::target(1, PLAYER).sacrifice(1))
    },
};
