use crate::testing::prelude::*;

pub const TEST_PAINFUL_LESSONS: Card = Card {
    name: TestCardName("Test Painful Lessons"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Test Painful Lessons", cost![2, B]);
            if_a_player().would(DRAW)
                .if_(Draw::AMOUNT.is_amount(at_least(2)))
                .instead(Draw::PLAYER.lose_life(Draw::AMOUNT)),
        }
    },
};
