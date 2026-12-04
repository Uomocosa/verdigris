use crate::testing::prelude::*;

pub const EZURIS_ARCHERS: Card = Card {
    name: TestCardName("Ezuri's Archers"),
    definition: || {
        card! {
            cards::creature("Ezuri's Archers", cost![G], pt!(1, 2));
            reach(),
            whenever(THIS.provided(BLOCKS_A_CREATURE & with(flying()).of(BLOCKED_CREATURE)), |_| THIS.get(pt!(+3, +0)).until_end_of_turn()),
        }
    },
};
