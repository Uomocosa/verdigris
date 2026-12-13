use crate::testing::prelude::*;

pub const TEST_GRAVEYARD_COST: Card = Card {
    name: TestCardName("Test Graveyard Cost"),
    definition: || {
        card! {
            cards::creature("Test Graveyard Cost", cost![1], pt!(1, 1));
            all(spell()).costs_more(cost![1]).to(vocabulary::terms::cast().from(GRAVEYARD)),
        }
    },
};
