use crate::testing::prelude::*;

pub const BARBARA_WRIGHT: Card = Card {
    name: TestCardName("Barbara Wright"),
    definition: || {
        card! {
            cards::creature("Barbara Wright", cost![1, W], pt!(1, 3))
                .supertype(cards::Supertype::Legendary)
                .subtype(vocabulary::HUMAN)
                .subtype(vocabulary::ADVISOR);
            all(enchantment()
                & vocabulary::card_text::filters::subtype(vocabulary::SAGA)
                & controlled_by(YOU))
                .gain(read_ahead()),
            doctors_companion(),
        }
    },
};
