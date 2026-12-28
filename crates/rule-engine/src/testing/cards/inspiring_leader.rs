use crate::testing::prelude::*;

pub const INSPIRING_LEADER: Card = Card {
    name: TestCardName("Inspiring Leader"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Inspiring Leader", cost![2, W])
                .supertype(cards::Supertype::Legendary)
                .subtype(vocabulary::BACKGROUND);
            all(vocabulary::card_text::filters::commander() & creature() & controlled_by(YOU))
                .gain(all(creature() & token() & controlled_by(YOU)).get_pt(2, 2)),
        }
    },
};
