use crate::testing::prelude::*;

pub const LORE_WEAVER: Card = Card {
    name: TestCardName("Lore Weaver"),
    definition: || {
        card! {
            cards::creature("Lore Weaver", cost![3, U], pt!(2, 2))
                .subtype(magic_vocabulary::HUMAN)
                .subtype(magic_vocabulary::WIZARD);
            partner_with("Ley Weaver"),
            activated(cost![5, U, U], target(1, PLAYER).draw(2)),
        }
    },
};
