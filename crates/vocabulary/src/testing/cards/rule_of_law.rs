use crate::prelude::*;
pub const RULE_OF_LAW: testing::ReferenceCard = testing::ReferenceCard {
    name: "Rule of Law",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Rule of Law", cost![2, W]);
            all(PLAYER).restriction::<events::Cast>(
                events::Cast::CASTER,
                !happened(PLAYER.cast(spell()))
                    .within(THIS_TURN)
                    .count()
                    .is(terms::Value(2).or_more()),
            ),
        }
    },
};
// no test_usage necessary
