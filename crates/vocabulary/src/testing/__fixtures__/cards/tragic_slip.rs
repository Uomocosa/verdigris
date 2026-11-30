use crate::cards;
use crate::cost;
use crate::creature;
use crate::effects;
use crate::pt;
use crate::rules;
use crate::testing;

pub const TRAGIC_SLIP: testing::ReferenceCard = testing::ReferenceCard {
    name: "Tragic Slip",
    definition: || {
        cards::instant("Tragic Slip", cost![B]).spell(effects::Effect {
            kind: effects::EffectKind::Conditional {
                when: rules::happened(effects::creature().died()).this_turn(),
                then: Box::new(effects::get(pt!(-13, -13)).kind),
                otherwise: Box::new(effects::get(pt!(-1, -1)).kind),
            },
            target: Some(effects::target(1, creature())),
            duration: effects::Duration::UntilEndOfTurn,
            follow_ups: [None, None, None, None],
            affected: None,
        })
    },
};
