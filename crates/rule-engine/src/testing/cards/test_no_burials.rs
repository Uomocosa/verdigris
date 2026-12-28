use crate::testing::prelude::*;

pub const TEST_NO_BURIALS: Card = Card {
    name: TestCardName("Test No Burials"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Test No Burials", cost![2]);
            if_(creature() & controlled_by(YOU))
                .would(PUT_INTO_GRAVEYARD)
                .instead(Then::Effects(Vec::new())),
        }
    },
};
