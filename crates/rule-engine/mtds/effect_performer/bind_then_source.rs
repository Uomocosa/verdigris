use bevy::prelude::Entity;

use crate::events;
use crate::rules;
use vocabulary::logic;
use vocabulary::terms;

pub fn bind_then_source(
    performer: &rules::EffectPerformer,
    then: &logic::Effect,
    source: Entity,
    chosen: Option<Entity>,
) -> logic::Effect {
    enum Target<'a> {
        Kind(&'a terms::EffectKind),
        Condition(&'a logic::Condition),
    }

    enum Bound {
        Kind(terms::EffectKind),
        Condition(logic::Condition),
    }

    fn recursion(
        target: &Target,
        bind: &dyn Fn(terms::ArgRef) -> terms::ArgRef,
        bound_effect: &dyn Fn(&logic::Effect) -> logic::Effect,
    ) -> Bound {
        let bound_kind =
            |kind: &terms::EffectKind| match recursion(&Target::Kind(kind), bind, bound_effect) {
                Bound::Kind(bound) => bound,
                Bound::Condition(_) => terms::EffectKind::Nothing,
            };
        let bound_condition = |condition: &logic::Condition| match recursion(
            &Target::Condition(condition),
            bind,
            bound_effect,
        ) {
            Bound::Condition(bound) => bound,
            Bound::Kind(_) => logic::Condition::True,
        };
        match target {
            Target::Kind(kind) => match kind {
                terms::EffectKind::LinkObjects { to, designation } => {
                    Bound::Kind(terms::EffectKind::LinkObjects {
                        to: bind(*to),
                        designation: *designation,
                    })
                }
                terms::EffectKind::Pair { partner } => Bound::Kind(terms::EffectKind::Pair {
                    partner: bind(*partner),
                }),
                terms::EffectKind::Conditional {
                    when,
                    then,
                    otherwise,
                } => Bound::Kind(terms::EffectKind::Conditional {
                    when: bound_condition(when),
                    then: Box::new(bound_kind(then)),
                    otherwise: Box::new(bound_kind(otherwise)),
                }),
                terms::EffectKind::ForEachPlayers { players, effect } => {
                    Bound::Kind(terms::EffectKind::ForEachPlayers {
                        players: *players,
                        effect: Box::new(bound_effect(effect)),
                    })
                }
                kind => Bound::Kind((*kind).clone()),
            },
            Target::Condition(condition) => match condition {
                logic::Condition::Of(role, inner) => Bound::Condition(logic::Condition::Of(
                    bind(*role),
                    Box::new(bound_condition(inner)),
                )),
                logic::Condition::Is(role) => Bound::Condition(logic::Condition::Is(bind(*role))),
                logic::Condition::All(conditions) => Bound::Condition(logic::Condition::All(
                    conditions.iter().map(&bound_condition).collect(),
                )),
                logic::Condition::Any(conditions) => Bound::Condition(logic::Condition::Any(
                    conditions.iter().map(&bound_condition).collect(),
                )),
                logic::Condition::Not(inner) => {
                    Bound::Condition(logic::Condition::Not(Box::new(bound_condition(inner))))
                }
                other => Bound::Condition((*other).clone()),
            },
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
        |kind: &terms::EffectKind| match recursion(&Target::Kind(kind), &bind, &bound_effect) {
            Bound::Kind(bound) => bound,
            Bound::Condition(_) => terms::EffectKind::Nothing,
        };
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
    use vocabulary::card_text::linked;
    use vocabulary::terms;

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
            .if_(vocabulary::logic::Condition::True);
        let bound = bind_then_source(&performer, &effect, source, Some(other));
        assert_eq!(
            bound.kind,
            terms::EffectKind::Conditional {
                when: vocabulary::logic::Condition::True,
                then: Box::new(terms::EffectKind::LinkObjects {
                    to: terms::ArgRef::Entity(other),
                    designation: EXILED,
                }),
                otherwise: Box::new(terms::EffectKind::Nothing),
            }
        );
        let this = terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY);
        let counted = vocabulary::logic::Condition::CountOf(
            Box::new(vocabulary::logic::Condition::Is(this)),
            vocabulary::logic::Comparison::Exactly(1),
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
