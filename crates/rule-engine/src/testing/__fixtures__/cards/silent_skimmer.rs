use crate::testing::prelude::*;

pub const SILENT_SKIMMER: Card = Card {
    name: TestCardName("Silent Skimmer"),
    definition: || {
        card! {
            cards::creature("Silent Skimmer", cost![3, B], pt!(0, 4))
                .subtype(vocabulary::ELDRAZI)
                .subtype(vocabulary::DRONE);
            devoid(),
            flying(),
            whenever(THIS.provided(ATTACK), |_| DEFENDING_PLAYER.lose_life(2)),
        }
    },
};
