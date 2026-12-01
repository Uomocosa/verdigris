use crate::OPPONENT;
use crate::card;
use crate::card_text;
use crate::cost;
use crate::events;
use crate::terms;
use crate::testing;

pub const LEYLINE_OF_THE_VOID: testing::ReferenceCard = testing::ReferenceCard {
    name: "Leyline of the Void",
    definition: || {
        card! {
            terms::CardDefinition::from_enchantment("Leyline of the Void", cost![2, B, B]);
            card_text::begin_the_game_with_it_on_the_battlefield(),
            card_text::if_a(card_text::card() & card_text::owned_by(OPPONENT))
                .would::<events::PutIntoGraveyard>()
                .instead(events::PutIntoGraveyard::OBJECT.exile()),
        }
    },
};
