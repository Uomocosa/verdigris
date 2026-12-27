use crate::testing::prelude::*;

pub const TEST_ATTACK_COST_TAPPER: Card = Card {
    name: TestCardName("Test Attack Mana Tapper"),
    definition: || {
        card! {
            cards::creature("Test Attack Mana Tapper", cost![1, W], pt!(1, 3));
            as_(
                THIS.provided(ATTACK),
                YOU.may(tap(up_to(1, creature() & controlled_by(YOU) & !tapped()))),
            ),
            whenever(THIS.provided(ATTACK), |_| YOU.gain_life(1)),
        }
    },
};
