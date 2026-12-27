use crate::testing::prelude::*;

pub const TEST_TIMID_FIELD: Card = Card {
    name: TestCardName("Test Timid Field"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Test Timid Field", cost![1, W]);
            all(creature())
                .restriction::<DeclareBlocker>(
                    DeclareBlocker::BLOCKER,
                    power()
                        .of(DeclareBlocker::BLOCKER)
                        .is(at_least(3)),
                )
        }
    },
};
