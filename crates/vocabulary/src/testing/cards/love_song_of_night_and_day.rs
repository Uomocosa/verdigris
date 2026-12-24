use crate::prelude::*;
use crate::testing;

pub const LOVE_SONG_OF_NIGHT_AND_DAY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Love Song of Night and Day",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Love Song of Night and Day", cost![2, W])
                .subtype(SAGA);
            read_ahead(),
            chapter(1, |_| {
                let opponent = target(1, player() & controlled_by(OPPONENT));
                YOU.draw(2) & opponent.draw(2)
            }),
            chapter(2, |_| creates(1, testing::tokens::BIRD_TOKEN.definition)),
            chapter(3, |_| put_counters(1 * PLUS_ONE_PLUS_ONE).to(target_up_to(2, creature()))),
        }
    },
};
// no test_usage necessary
