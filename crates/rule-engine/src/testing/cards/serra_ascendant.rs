use crate::testing::prelude::*;

pub const SERRA_ASCENDANT: Card = Card {
    name: TestCardName("Serra Ascendant"),
    definition: || {
        card! {
            cards::creature("Serra Ascendant", cost![W], pt!(1, 1));
            lifelink(),
            this().get(pt!(5, 5)).as_long_as(life().of(YOU).is(at_least(30))),
            this().gain(flying()).as_long_as(life().of(YOU).is(at_least(30))),
        }
    },
};
