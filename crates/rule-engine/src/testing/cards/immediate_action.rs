use crate::testing::prelude::*;

pub const IMMEDIATE_ACTION: Card = Card {
    name: TestCardName("Immediate Action"),
    definition: || {
        card! {
            cards::conspiracy("Immediate Action");
            hidden_agenda(),
            all(creature() & controlled_by(YOU) & magic_vocabulary::card_text::conditions::chosen_name_of(THIS))
                .gain(haste())
                .functions_in(magic_vocabulary::terms::ZoneName::Command)
                .as_long_as(!THIS.is(magic_vocabulary::FACE_DOWN_CONSPIRACY)),
        }
    },
};
