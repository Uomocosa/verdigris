use crate::cards::{ELF, SCOUT};
use crate::testing::prelude::*;

pub const SAFEHOLD_ELITE: Card = Card {
    name: TestCardName("Safehold Elite"),
    definition: || {
        card! {
            cards::creature("Safehold Elite", cost![1, G], pt!(2, 2))
                .subtype(ELF)
                .subtype(SCOUT);
            persist(),
        }
    },
};
