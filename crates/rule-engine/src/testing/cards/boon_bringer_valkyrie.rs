use crate::testing::prelude::*;

pub const BOON_BRINGER_VALKYRIE: Card = Card {
    name: TestCardName("Boon-Bringer Valkyrie"),
    definition: || {
        card! {
            cards::creature("Boon-Bringer Valkyrie", cost![3, W, W], pt!(4, 4))
                .subtype(magic_vocabulary::ANGEL)
                .subtype(magic_vocabulary::WARRIOR);
            backup(1),
            flying(),
            first_strike(),
            lifelink(),
        }
    },
};
