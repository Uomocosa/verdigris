use crate::card;
use crate::card_text;
use crate::cost;
use crate::events;
use crate::rules;
use crate::terms;
use crate::testing;

pub const THOUGHT_REFLECTION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Thought Reflection",
    definition: || {
        card! {
            terms::CardDefinition::from_enchantment("Thought Reflection", cost![4, U, U]);
            card_text::if_you().would::<events::Draw>().instead(vec![
                rules::EventTemplate::Draw {
                    who: events::Draw::PLAYER.into(),
                    amount: rules::Amount::FromArg(events::Draw::AMOUNT),
                },
                rules::EventTemplate::Draw {
                    who: events::Draw::PLAYER.into(),
                    amount: rules::Amount::FromArg(events::Draw::AMOUNT),
                },
            ]),
        }
    },
};
