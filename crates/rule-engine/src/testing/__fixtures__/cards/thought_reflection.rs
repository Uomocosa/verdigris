use crate::testing::prelude::*;

pub const THOUGHT_REFLECTION: Card = Card {
    name: TestCardName("Thought Reflection"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Thought Reflection", cost![4, U, U]);
            if_you().would::<Draw>().instead(vec![
                EventTemplate::Draw {
                    who: Draw::PLAYER.into(),
                    amount: Amount::FromArg(Draw::AMOUNT),
                },
                EventTemplate::Draw {
                    who: Draw::PLAYER.into(),
                    amount: Amount::FromArg(Draw::AMOUNT),
                },
            ]),
        }
    },
};
