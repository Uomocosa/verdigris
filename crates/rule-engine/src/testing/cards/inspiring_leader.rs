use crate::testing::prelude::*;

pub const INSPIRING_LEADER: Card = Card {
    name: TestCardName("Inspiring Leader"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Inspiring Leader", cost![2, W])
                .supertype(cards::Supertype::Legendary)
                .subtype(magic_vocabulary::BACKGROUND);
            all(magic_vocabulary::card_text::filters::commander() & creature() & owned_by(YOU))
                .gain(all(creature() & token() & controlled_by(YOU)).get(pt!(2, 2))),
        }
    },
};
