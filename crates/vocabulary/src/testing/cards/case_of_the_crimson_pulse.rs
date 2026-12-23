use crate::prelude::*;
pub const CASE_OF_THE_CRIMSON_PULSE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Case of the Crimson Pulse",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Case of the Crimson Pulse", cost![2, R])
                .subtype(CASE);
            when(THIS.provided(ENTER), |_| YOU.discard(1) & YOU.draw(2)),
            to_solve(cards_in_hand().of(YOU).is(exactly(0))),
            solved(Ability::from(at(beginning_of(UPKEEP).of(YOU), |_| {
                YOU.discard(terms::Amount::Count(Box::new(
                    card() & in_zone(HAND.of(YOU)),
                ))) & YOU.draw(2)
            }))),
        }
    },
};
// no test_usage necessary
