use crate::card;
use crate::card_text;
use crate::cost;
use crate::events;
use crate::terms;
use crate::testing;

pub const THOUGHT_REFLECTION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Thought Reflection",
    definition: || {
        card! {
            terms::CardDefinition::from_enchantment("Thought Reflection", cost![4, U, U]);
            card_text::if_you().would::<events::Draw>().instead(vec![
                terms::EventTemplate::Draw {
                    who: events::Draw::PLAYER.into(),
                    amount: terms::Amount::FromArg(events::Draw::AMOUNT),
                },
                terms::EventTemplate::Draw {
                    who: events::Draw::PLAYER.into(),
                    amount: terms::Amount::FromArg(events::Draw::AMOUNT),
                },
            ]),
        }
    },
};
