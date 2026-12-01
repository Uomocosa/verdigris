use crate::HUMAN;
use crate::WIZARD;
use crate::YOU;
use crate::card;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::events;
use crate::pt;
use crate::testing;

pub const LABORATORY_MANIAC: testing::ReferenceCard = testing::ReferenceCard {
    name: "Laboratory Maniac",
    definition: || {
        card! {
            cards::creature("Laboratory Maniac", cost![2, U], pt!(2, 2))
                .subtype(HUMAN)
                .subtype(WIZARD);
            card_text::if_you().would::<events::DrawFromEmptyLibrary>().instead(YOU.win_the_game()),
        }
    },
};
