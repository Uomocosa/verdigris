use crate::testing::prelude::*;

pub const CONCORDANT_CROSSROADS: Card = Card {
    name: TestCardName("Concordant Crossroads"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Concordant Crossroads", cost![G])
                .supertype(cards::Supertype::World);
            all(creature()).gain(haste()),
        }
    },
};
