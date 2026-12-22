use crate::prelude::*;
use crate::testing;

pub const HISTORY_OF_BENALIA: testing::ReferenceCard = testing::ReferenceCard {
    name: "History of Benalia",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("History of Benalia", cost![1, W, W])
                .subtype(SAGA);
            enters_with(1 * LORE),
            chapter(1, |_| creates(1, testing::tokens::KNIGHT_TOKEN_WITH_VIGILANCE.definition)),
            chapter(2, |_| creates(1, testing::tokens::KNIGHT_TOKEN_WITH_VIGILANCE.definition)),
            chapter(3, |_| {
                each(creature() & subtype(KNIGHT) & controlled_by(YOU))
                    .get(pt!(2, 1))
                    .until_end_of_turn()
            }),
        }
    },
};
// no test_usage necessary
