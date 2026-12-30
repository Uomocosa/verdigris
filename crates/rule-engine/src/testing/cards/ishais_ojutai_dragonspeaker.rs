use crate::testing::prelude::*;

pub const ISHAI_OJUTAI_DRAGONSLAYER: Card = Card {
    name: TestCardName("Ishai, Ojutai Dragonspeaker"),
    definition: || {
        card! {
            cards::creature("Ishai, Ojutai Dragonspeaker", cost![2, W, U], pt!(1, 1))
                .supertype(cards::Supertype::Legendary)
                .subtype(magic_vocabulary::BIRD)
                .subtype(magic_vocabulary::MONK);
            flying(),
            whenever(OPPONENT.cast(spell()), |_| magic_vocabulary::card_text::put_counters(1 * PLUS_ONE_PLUS_ONE).on(THIS)),
            partner(),
        }
    },
};
