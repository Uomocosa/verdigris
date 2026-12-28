use crate::testing::prelude::*;

pub const TEST_DOUBLE_AGENDA: Card = Card {
    name: TestCardName("Test Double Agenda"),
    definition: || {
        card! {
            cards::conspiracy("Test Double Agenda");
            double_agenda(),
            all(creature() & controlled_by(YOU) & vocabulary::card_text::conditions::chosen_name_of(THIS))
                .gain(haste())
                .functions_in(vocabulary::terms::ZoneName::Command)
                .as_long_as(!THIS.is(vocabulary::FACE_DOWN_CONSPIRACY)),
        }
    },
};
