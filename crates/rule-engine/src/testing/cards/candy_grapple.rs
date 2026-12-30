use crate::testing::prelude::*;

pub const CANDY_GRAPPLE: Card = Card {
    name: TestCardName("Candy Grapple"),
    definition: || {
        card! {
            cards::instant("Candy Grapple", cost![1, B]);
            magic_vocabulary::keywords::bargain(),
            target(1, creature())
                .get(pt!(-5, -5))
                .until_end_of_turn()
                .if_(magic_vocabulary::keywords::was_bargained())
                .otherwise(
                    target(1, creature()).get(pt!(-3, -3)).until_end_of_turn()
                ),
        }
    },
};
