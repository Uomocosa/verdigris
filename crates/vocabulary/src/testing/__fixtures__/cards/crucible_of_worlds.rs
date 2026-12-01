use crate::GRAVEYARD;
use crate::card;
use crate::card_text;
use crate::cards;
use crate::cost;
use crate::testing;

pub const CRUCIBLE_OF_WORLDS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Crucible of Worlds",
    definition: || {
        card! {
            cards::CardDefinition::from_artifact("Crucible of Worlds", cost![3]);
            card_text::you().play_lands_from(GRAVEYARD),
        }
    },
};
