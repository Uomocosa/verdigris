use bevy::prelude::Entity;

use crate::events;
use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::terms;

pub fn bind_then_source(
    performer: &rules::EffectPerformer,
    then: &logic::Effect,
    source: Entity,
    chosen: Option<Entity>,
) -> logic::Effect {
    fn recursion(
        kind: &terms::EffectKind,
        performer: &rules::EffectPerformer,
        source: Entity,
        chosen: Option<Entity>,
        bind: &dyn Fn(terms::ArgRef) -> terms::ArgRef,
        bound_effect: &dyn Fn(&logic::Effect) -> logic::Effect,
    ) -> terms::EffectKind {
        match kind {
            terms::EffectKind::LinkObjects { to, designation } => terms::EffectKind::LinkObjects {
                to: bind(*to),
                designation: *designation,
            },
            terms::EffectKind::Pair { partner } => terms::EffectKind::Pair {
                partner: bind(*partner),
            },
            terms::EffectKind::Conditional {
                when,
                then,
                otherwise,
            } => terms::EffectKind::Conditional {
                when: performer.bind_then_condition(when, source, chosen),
                then: Box::new(recursion(
                    then,
                    performer,
                    source,
                    chosen,
                    bind,
                    bound_effect,
                )),
                otherwise: Box::new(recursion(
                    otherwise,
                    performer,
                    source,
                    chosen,
                    bind,
                    bound_effect,
                )),
            },
            terms::EffectKind::ForEachPlayers { players, effect } => {
                terms::EffectKind::ForEachPlayers {
                    players: *players,
                    effect: Box::new(bound_effect(effect)),
                }
            }
            terms::EffectKind::ForEachObjects { filter, effect } => {
                terms::EffectKind::ForEachObjects {
                    filter: filter.clone(),
                    effect: Box::new(bound_effect(effect)),
                }
            }
            other => (*other).clone(),
        }
    }
    let this = terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY);
    let bind = |reference: terms::ArgRef| match reference {
        r if r == this => terms::ArgRef::Entity(source),
        terms::ArgRef::Chosen => chosen.map_or(reference, terms::ArgRef::Entity),
        _ => reference,
    };
    let bound_effect = |effect: &logic::Effect| performer.bind_then_source(effect, source, chosen);
    let bound_kind =
        |kind: &terms::EffectKind| recursion(kind, performer, source, chosen, &bind, &bound_effect);
    logic::Effect {
        kind: bound_kind(&then.kind),
        follow_ups: std::array::from_fn(|i| {
            then.follow_ups.get(i).and_then(|kind| kind.as_ref()).map(&bound_kind)
        }),
        then: then.then.as_deref().map(|next| Box::new(bound_effect(next))),
        target: then.target.clone(),
        affected: then.affected,
        duration: then.duration,
        may: then.may,
        object: then.object.map(bind),
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::EXILED;
    use crate::THIS;
    use crate::events;
    use crate::rules;
    use magic_vocabulary::card_text::linked;
    use magic_vocabulary::terms;

    use super::bind_then_source;

    #[test]
    fn test_usage() {
        let source = Entity::from_raw_u32(1).unwrap();
        let other = Entity::from_raw_u32(2).unwrap();
        let performer = rules::EffectPerformer;
        let effect = linked(terms::ArgRef::Created, THIS, EXILED);
        let bound = bind_then_source(&performer, &effect, source, None);
        assert_eq!(
            bound.kind,
            terms::EffectKind::LinkObjects {
                to: terms::ArgRef::Entity(source),
                designation: EXILED,
            }
        );
        let effect = linked(terms::ArgRef::Created, terms::ArgRef::Entity(other), EXILED);
        let bound = bind_then_source(&performer, &effect, source, None);
        assert_eq!(
            bound.kind,
            terms::EffectKind::LinkObjects {
                to: terms::ArgRef::Entity(other),
                designation: EXILED,
            }
        );
        let effect = linked(terms::ArgRef::Created, terms::ArgRef::Chosen, EXILED);
        let bound = bind_then_source(&performer, &effect, source, Some(other));
        assert_eq!(
            bound.kind,
            terms::EffectKind::LinkObjects {
                to: terms::ArgRef::Entity(other),
                designation: EXILED,
            }
        );
        let effect = linked(terms::ArgRef::Created, terms::ArgRef::Chosen, EXILED)
            .if_(magic_vocabulary::logic::Condition::True);
        let bound = bind_then_source(&performer, &effect, source, Some(other));
        assert_eq!(
            bound.kind,
            terms::EffectKind::Conditional {
                when: magic_vocabulary::logic::Condition::True,
                then: Box::new(terms::EffectKind::LinkObjects {
                    to: terms::ArgRef::Entity(other),
                    designation: EXILED,
                }),
                otherwise: Box::new(terms::EffectKind::Nothing),
            }
        );
        let this = terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY);
        let counted = magic_vocabulary::logic::Condition::CountOf(
            Box::new(magic_vocabulary::logic::Condition::Is(this)),
            magic_vocabulary::logic::Comparison::Exactly(1),
        );
        let effect = linked(terms::ArgRef::Created, THIS, EXILED).if_(counted.clone());
        let bound = bind_then_source(&performer, &effect, source, None);
        assert_eq!(
            bound.kind,
            terms::EffectKind::Conditional {
                when: counted,
                then: Box::new(terms::EffectKind::LinkObjects {
                    to: terms::ArgRef::Entity(source),
                    designation: EXILED,
                }),
                otherwise: Box::new(terms::EffectKind::Nothing),
            },
            "only Of, Is, All, Any and Not conditions are bound; a THIS inside a count stays unbound"
        );
    }
}
