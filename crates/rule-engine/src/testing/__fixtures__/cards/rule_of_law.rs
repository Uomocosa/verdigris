use crate::PLAYER;
use crate::card;
use crate::cards;
use crate::cost;
use crate::events;
use crate::rules;
use crate::statics;
use crate::testing;

pub const RULE_OF_LAW: testing::Card = testing::Card {
    name: testing::TestCardName("Rule of Law"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Rule of Law", cost![2, W]);
            statics::all(PLAYER).restriction::<events::Cast>(
                events::Cast::CASTER,
                rules::RestrictionId("rule-of-law/one-spell"),
                !rules::happened(
                    rules::cast_by(PLAYER).count().is(rules::Value(2).or_more()),
                )
                .this_turn(),
            ),
        }
    },
};
