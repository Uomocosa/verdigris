use crate::testing::prelude::*;

pub const LEY_WEAVER: Card = Card {
    name: TestCardName("Ley Weaver"),
    definition: || {
        card! {
            cards::creature("Ley Weaver", cost![3, G], pt!(2, 2))
                .subtype(vocabulary::HUMAN)
                .subtype(vocabulary::DRUID);
            partner_with("Lore Weaver"),
            activated(cost![] & tap_this(), target(2, land()).untap()),
        }
    },
};
