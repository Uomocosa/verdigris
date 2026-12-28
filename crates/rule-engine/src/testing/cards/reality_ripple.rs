use crate::testing::prelude::*;

pub const REALITY_RIPPLE: Card = Card {
    name: TestCardName("Reality Ripple"),
    definition: || {
        cards::instant("Reality Ripple", cost![1, U])
            .spell(phase_out(target(1, artifact() | creature() | land())))
    },
};
