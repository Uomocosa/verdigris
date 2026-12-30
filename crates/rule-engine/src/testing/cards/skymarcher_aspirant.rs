use crate::testing::prelude::*;

pub const SKYMARCHER_ASPIRANT: Card = Card {
    name: TestCardName("Skymarcher Aspirant"),
    definition: || {
        card! {
            cards::creature("Skymarcher Aspirant", cost![W], pt!(2, 1))
                .subtype(magic_vocabulary::VAMPIRE)
                .subtype(magic_vocabulary::SOLDIER);
            ascend(),
            this().gain(flying()).as_long_as(YOU.is(CITYS_BLESSING)),
        }
    },
};
