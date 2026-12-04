use crate::testing::prelude::*;

pub const BLADEBRAND: Card = Card {
    name: TestCardName("Bladebrand"),
    definition: || {
        cards::instant("Bladebrand", cost![1, B])
            .spell(target(1, creature()).gain(deathtouch()).until_end_of_turn() & YOU.draw(1))
    },
};
