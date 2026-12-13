use crate::testing::prelude::*;

pub const THALIA_GUARDIAN_OF_THRABEN: Card = Card {
    name: TestCardName("Thalia, Guardian of Thraben"),
    definition: || {
        card! {
            cards::creature("Thalia, Guardian of Thraben", cost![1, W], pt!(2, 1))
                .supertype(cards::Supertype::Legendary)
                .subtype(cards::HUMAN)
                .subtype(cards::SOLDIER);
            first_strike(),
            all(noncreature_spell())
                .costs_more(cost![1])
                .to(vocabulary::terms::cast()),
        }
    },
};
