use crate::prelude::*;
pub const CRUCIBLE_OF_WORLDS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Crucible of Worlds",
    definition: || {
        card! {
            logic::CardDefinition::from_artifact("Crucible of Worlds", cost![3]);
            card_text::you().play_lands_from(GRAVEYARD),
        }
    },
};
