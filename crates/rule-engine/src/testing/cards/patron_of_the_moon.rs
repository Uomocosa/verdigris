use crate::testing::prelude::*;

pub const PATRON_OF_THE_MOON: Card = Card {
    name: TestCardName("Patron of the Moon"),
    definition: || {
        card! {
            cards::creature("Patron of the Moon", cost![5, U, U], pt!(5, 4))
                .subtype(magic_vocabulary::SPIRIT)
                .subtype(magic_vocabulary::MOONFOLK);
            magic_vocabulary::keywords::offering(magic_vocabulary::card_text::filters::subtype(
                magic_vocabulary::MOONFOLK,
            )),
            flying(),
        }
    },
};
