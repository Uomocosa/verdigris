use crate::OPPONENT;
use crate::abilities;
use crate::card;
use crate::cards;
use crate::cost;
use crate::effects;
use crate::events;
use crate::statics;
use crate::testing;

pub const LEYLINE_OF_THE_VOID: testing::ReferenceCard = testing::ReferenceCard {
    name: "Leyline of the Void",
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Leyline of the Void", cost![2, B, B]);
            abilities::begin_the_game_with_it_on_the_battlefield(),
            statics::if_a(effects::card() & effects::owned_by(OPPONENT))
                .would::<events::PutIntoGraveyard>()
                .instead(events::PutIntoGraveyard::OBJECT.exile()),
        }
    },
};
