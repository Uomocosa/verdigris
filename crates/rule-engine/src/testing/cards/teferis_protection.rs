use crate::testing::prelude::*;

pub const TEFERIS_PROTECTION: Card = Card {
    name: TestCardName("Teferi's Protection"),
    definition: || {
        cards::instant("Teferi's Protection", cost![2, W])
            .spell(phase_out(all(permanent() & controlled_by(YOU))))
    },
};
