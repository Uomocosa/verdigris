use crate::testing::prelude::*;

pub const WOODLAND_CHANGELING: Card = Card {
    name: TestCardName("Woodland Changeling"),
    definition: || {
        card! {
            cards::creature("Woodland Changeling", cost![1, G], pt!(2, 2))
                .subtype(magic_vocabulary::SHAPESHIFTER);
            changeling(),
        }
    },
};
