use crate::testing::prelude::*;

pub const STEELING_STANCE: Card = Card {
    name: TestCardName("Steeling Stance"),
    definition: || {
        card! {
            cards::instant("Steeling Stance", cost![1, W, W]).spell(
                each(creature() & controlled_by(YOU)).get(pt!(+1, +1)).until_end_of_turn(),
            );
            forecast(
                cost![W] & reveal_this(),
                target(1, creature()).get(pt!(+1, +1)).until_end_of_turn(),
            ),
        }
    },
};
