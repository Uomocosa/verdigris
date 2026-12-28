use crate::testing::prelude::*;

pub const PATRON_OF_THE_MOON: Card = Card {
    name: TestCardName("Patron of the Moon"),
    definition: || {
        card! {
            cards::creature("Patron of the Moon", cost![5, U, U], pt!(5, 4))
                .subtype(vocabulary::SPIRIT)
                .subtype(vocabulary::MOONFOLK);
            vocabulary::keywords::offering(vocabulary::card_text::filters::subtype(
                vocabulary::MOONFOLK,
            )),
            flying(),
        }
    },
};
