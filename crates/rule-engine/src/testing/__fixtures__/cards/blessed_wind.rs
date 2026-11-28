use crate::testing::prelude::*;

pub const BLESSED_WIND: Card = Card {
    name: TestCardName("Blessed Wind"),
    definition: || {
        cards::sorcery("Blessed Wind", cost![7, W, W])
            .spell(target(1, PLAYER).do_(set_life_total(20)))
    },
};
