use crate::testing::prelude::*;

pub const WRETCHED_GRYFF: Card = Card {
    name: TestCardName("Wretched Gryff"),
    definition: || {
        card! {
            cards::creature("Wretched Gryff", cost![7], pt!(3, 4))
                .subtype(magic_vocabulary::ELDRAZI)
                .subtype(magic_vocabulary::HIPPOGRIFF);
            magic_vocabulary::keywords::emerge(cost![5, U]),
            whenever(THIS.provided(CAST), |_| draw(1)),
            flying(),
        }
    },
};
