use crate::PLAYER;
use crate::card;
use crate::card_text;
use crate::cost;
use crate::events;
use crate::terms;
use crate::testing;

pub const RULE_OF_LAW: testing::ReferenceCard = testing::ReferenceCard {
    name: "Rule of Law",
    definition: || {
        card! {
            terms::CardDefinition::from_enchantment("Rule of Law", cost![2, W]);
            card_text::all(PLAYER).restriction::<events::Cast>(
                events::Cast::CASTER,
                !card_text::happened(
                    card_text::cast_by(PLAYER).count().is(terms::Value(2).or_more()),
                )
                .this_turn(),
            ),
        }
    },
};
