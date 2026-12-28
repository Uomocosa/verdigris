use crate::testing::prelude::*;

pub const SECRETS_OF_THE_GOLDEN_CITY: Card = Card {
    name: TestCardName("Secrets of the Golden City"),
    definition: || {
        cards::sorcery("Secrets of the Golden City", cost![1, U, U])
            .keyword(ascend())
            .spell(draw(3).if_(YOU.is(CITYS_BLESSING)).otherwise(draw(2)))
    },
};
