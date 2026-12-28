use crate::testing::prelude::*;

pub const LOXODON_SURVEYOR: Card = Card {
    name: TestCardName("Loxodon Surveyor"),
    definition: || {
        card! {
            cards::creature("Loxodon Surveyor", cost![2, G], pt!(3, 3))
                .subtype(vocabulary::ELEPHANT)
                .subtype(vocabulary::SCOUT);
            start_your_engines(),
            max_speed(vocabulary::logic::Ability::from(
                activated(cost![3] & exile(THIS), draw(1)).functions_in(GRAVEYARD)
            )),
        }
    },
};
