use crate::prelude::*;
pub const LEYLINE_OF_THE_VOID: testing::ReferenceCard = testing::ReferenceCard {
    name: "Leyline of the Void",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Leyline of the Void", cost![2, B, B]);
            begin_the_game_with_it_on_the_battlefield(),
            if_a(card() & owned_by(OPPONENT))
                .would(logic::Definition::<events::PutIntoGraveyard>::event::<events::PutIntoGraveyard>())
                .instead(events::PutIntoGraveyard::OBJECT.exile()),
        }
    },
};
// no test_usage necessary
