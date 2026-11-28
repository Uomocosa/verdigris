use crate::testing::prelude::*;

pub const REGENERATE: Card = Card {
    name: TestCardName("Regenerate"),
    definition: || {
        cards::instant("Regenerate", cost![1, G]).spell(regenerate(target(1, creature())))
    },
};
