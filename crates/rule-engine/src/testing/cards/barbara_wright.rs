use crate::testing::prelude::*;

pub const BARBARA_WRIGHT: Card = Card {
    name: TestCardName("Barbara Wright"),
    definition: || {
        card! {
            cards::creature("Barbara Wright", cost![1, W], pt!(1, 3))
                .supertype(cards::Supertype::Legendary)
                .subtype(magic_vocabulary::HUMAN)
                .subtype(magic_vocabulary::ADVISOR);
            all(enchantment()
                & magic_vocabulary::SAGA
                & controlled_by(YOU))
                .gain(read_ahead()),
            doctors_companion(),
        }
    },
};
