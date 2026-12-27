use crate::testing::prelude::*;

pub const TEST_ATTACK_COST_PAYER: Card = Card {
    name: TestCardName("Test Attack Mana Payer"),
    definition: || {
        card! {
            cards::creature("Test Attack Mana Payer", cost![2, R], pt!(2, 2));
            as_(THIS.provided(ATTACK), YOU.may(pay(cost![1]))),
            as_(
                THIS.provided(ATTACK),
                YOU.may(tap(up_to(1, creature() & controlled_by(YOU) & !tapped()))),
            ),
        }
    },
};
