use crate::testing::prelude::*;

pub const LEY_WEAVER: Card = Card {
    name: TestCardName("Ley Weaver"),
    definition: || {
        card! {
            cards::creature("Ley Weaver", cost![3, G], pt!(2, 2))
                .subtype(magic_vocabulary::HUMAN)
                .subtype(magic_vocabulary::DRUID);
            partner_with("Lore Weaver"),
            activated(cost![] & tap(THIS), target(2, land()).untap()),
        }
    },
};
