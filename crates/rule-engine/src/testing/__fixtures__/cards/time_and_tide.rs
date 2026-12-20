use crate::testing::prelude::*;

pub const TIME_AND_TIDE: Card = Card {
    name: TestCardName("Time and Tide"),
    definition: || {
        cards::instant("Time and Tide", cost![U, U]).spell(
            phase_in_all(phased_out() & card_type(CREATURE))
                & phase_out_all(creature() & with(phasing())),
        )
    },
};
