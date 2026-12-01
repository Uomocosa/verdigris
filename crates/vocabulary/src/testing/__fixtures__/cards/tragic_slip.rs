use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::creature;
use crate::logic;
use crate::pt;
use crate::rules;
use crate::terms;
use crate::testing;

pub const TRAGIC_SLIP: testing::ReferenceCard = testing::ReferenceCard {
    name: "Tragic Slip",
    definition: || {
        cards::instant("Tragic Slip", cost![B]).spell(logic::Effect {
            kind: terms::EffectKind::Conditional {
                when: rules::happened(card_text::creature().died()).this_turn(),
                then: Box::new(card_text::get(pt!(-13, -13)).kind),
                otherwise: Box::new(card_text::get(pt!(-1, -1)).kind),
            },
            target: Some(card_text::target(1, creature())),
            duration: terms::Duration::UntilEndOfTurn,
            follow_ups: [None, None, None, None],
            affected: None,
        })
    },
};
