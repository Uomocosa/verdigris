use crate::testing::prelude::*;

pub const TEST_LAST_STAND: Card = Card {
    name: TestCardName("Test Last Stand"),
    definition: || {
        card! {
            cards::creature("Test Last Stand", cost![2, B], pt!(3, 3));
            when(
                THIS.provided(DIE).if_(power().of(THIS).is(at_least(3))),
                |_| draw(1),
            ),
        }
    },
};
