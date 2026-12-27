use crate::testing::prelude::*;

pub const BOON_BRINGER_VALKYRIE: Card = Card {
    name: TestCardName("Boon-Bringer Valkyrie"),
    definition: || {
        card! {
            cards::creature("Boon-Bringer Valkyrie", cost![3, W, W], pt!(4, 4))
                .subtype(vocabulary::ANGEL)
                .subtype(vocabulary::WARRIOR);
            backup(1),
            flying(),
            first_strike(),
            lifelink(),
        }
    },
};
