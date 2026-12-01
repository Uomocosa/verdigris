use crate::prelude::*;
pub const BORDERLAND_MARAUDER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Borderland Marauder",
    definition: || {
        card! {
            cards::creature("Borderland Marauder", cost![1, R], pt!(1, 2))
                .subtype(HUMAN);
            card_text::whenever(THIS.attacks(), THIS.get(pt!(+2, +0))),
        }
    },
};
