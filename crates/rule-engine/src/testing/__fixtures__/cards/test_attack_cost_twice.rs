use crate::testing::prelude::*;

pub const TEST_ATTACK_COST_TWICE: Card = Card {
    name: TestCardName("Test Attack Cost Twice"),
    definition: || {
        card! {
            cards::creature("Test Attack Cost Twice", cost![2, R], pt!(2, 2));
            as_(
                THIS.provided(ATTACK),
                YOU.may(tap(up_to(1, creature() & controlled_by(YOU) & !tapped()))),
            ),
            as_(
                THIS.provided(ATTACK),
                YOU.may(tap(up_to(1, creature() & controlled_by(YOU) & !tapped()))),
            ),
        }
    },
};
