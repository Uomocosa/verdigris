use crate::PLAYER;
use crate::card;
use crate::card_text;
use crate::cards;
use crate::cost;
use crate::events;
use crate::rules;
use crate::testing;

pub const RULE_OF_LAW: testing::ReferenceCard = testing::ReferenceCard {
    name: "Rule of Law",
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Rule of Law", cost![2, W]);
            card_text::all(PLAYER).restriction::<events::Cast>(
                events::Cast::CASTER,
                !rules::happened(
                    rules::cast_by(PLAYER).count().is(rules::Value(2).or_more()),
                )
                .this_turn(),
            ),
        }
    },
};
