use crate::testing::prelude::*;

pub const ERINIS_GLOOM_STALKER: Card = Card {
    name: TestCardName("Erinis, Gloom Stalker"),
    definition: || {
        card! {
            cards::creature("Erinis, Gloom Stalker", cost![2, G], pt!(3, 3))
                .supertype(cards::Supertype::Legendary)
                .subtype(vocabulary::HALFLING)
                .subtype(vocabulary::RANGER);
            deathtouch(),
            whenever(THIS.provided(ATTACK), |_| {
                vocabulary::card_text::put(target(1, land().in_zone(GRAVEYARD.of(YOU))))
                    .from(GRAVEYARD)
                    .into(vocabulary::BATTLEFIELD.under(vocabulary::terms::arg_ref::OWNER))
            }),
            choose_a_background(),
        }
    },
};
