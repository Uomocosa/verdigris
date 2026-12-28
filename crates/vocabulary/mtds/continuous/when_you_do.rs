use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

pub fn when_you_do(
    ability: terms::Continuous,
    follow_up: impl FnOnce(terms::ArgRef) -> logic::Effect,
) -> Vec<terms::Modification> {
    let zone = match &ability.modification {
        terms::Modification::Rule(rule) => match &rule.change {
            terms::Change::Instead {
                then: terms::Then::Effects(effects),
                ..
            } => {
                let mut pending: Vec<&logic::Effect> = effects.iter().collect();
                let mut kinds: Vec<&terms::EffectKind> = Vec::new();
                while let Some(effect) = pending.pop() {
                    kinds.push(&effect.kind);
                    kinds.extend(effect.follow_ups.iter().flatten());
                    if let Some(then) = &effect.then {
                        pending.push(then);
                    }
                }
                kinds.iter().find_map(|kind| match kind {
                    terms::EffectKind::Exile | terms::EffectKind::ExileObjects(_) => {
                        Some(terms::ZoneName::Exile)
                    }
                    terms::EffectKind::PutIntoZone { zone, .. } => Some((*zone).into()),
                    _ => None,
                })
            }
            _ => None,
        },
        _ => None,
    };
    let Some(zone) = zone else {
        return vec![ability.into()];
    };
    let it = terms::ArgRef::NewObjectIn {
        object: events::MoveToZone::OBJECT,
        zone: events::MoveToZone::TO,
    };
    let trigger = card_text::when(
        ability.filter.clone().provided(card_text::put_into(zone) & card_text::this_way()),
        |_| follow_up(it),
    )
    .functions_in(zone);
    vec![ability.into(), trigger.into()]
}

#[cfg(test)]
mod tests {
    use super::when_you_do;
    use crate::card_text;
    use crate::card_text::{BY_DISCARD, exile, put};
    use crate::cost;
    use crate::terms;
    use crate::terms::arg_ref::OWNER;
    use crate::{GRAVEYARD, HAND, PUT_INTO_GRAVEYARD, THIS, YOU};

    #[test]
    fn test_usage() {
        let replacement = card_text::if_(THIS)
            .would(PUT_INTO_GRAVEYARD & BY_DISCARD)
            .instead(exile(THIS))
            .functions_in(HAND);
        let abilities = when_you_do(replacement.clone(), |it| {
            YOU.may(it.cast_for(cost![R])).otherwise(put(it).into(GRAVEYARD.of(OWNER)))
        });
        assert_eq!(abilities.len(), 2, "702.35a: two linked abilities");
        assert_eq!(abilities[0], terms::Modification::from(replacement.clone()));
        let terms::Modification::Triggered(trigger) = &abilities[1] else {
            panic!("the second ability is the trigger");
        };
        assert_eq!(trigger.functions_in, Some(terms::ZoneName::Exile));
        assert!(
            trigger.event.joins_this_way(),
            "607.2b: the builder adds this_way() itself"
        );
        let terms::TriggerEvent::Provided { subject, .. } = &trigger.event else {
            panic!("the trigger waits for the exile");
        };
        assert_eq!(*subject, replacement.filter);
    }
}
