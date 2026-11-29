use crate::card;
use crate::cards;
use crate::cost;
use crate::events;
use crate::pt;
use crate::rules;
use crate::rules::traits::event::Event;
use crate::statics;
use crate::testing;

pub const LABORATORY_MANIAC: testing::ReferenceCard = testing::ReferenceCard {
    name: "Laboratory Maniac",
    definition: || {
        card! {
            cards::creature("Laboratory Maniac", cost![2, U], pt!(2, 2))
                .subtype(cards::HUMAN)
                .subtype(cards::WIZARD);
            statics::you().instead(
                events::DrawFromEmptyLibrary::ID,
                events::DrawFromEmptyLibrary::PLAYER,
                rules::Condition::True,
                vec![rules::EventTemplate::WinGame {
                    who: events::DrawFromEmptyLibrary::PLAYER.into(),
                }],
            ),
        }
    },
};
