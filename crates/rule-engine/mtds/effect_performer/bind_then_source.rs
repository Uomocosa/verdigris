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
    let this = terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY);
    let bind = |reference: terms::ArgRef| {
        if reference == this {
            terms::ArgRef::Entity(source)
        } else if reference == terms::ArgRef::Chosen {
            chosen.map_or(reference, terms::ArgRef::Entity)
        } else {
            reference
        }
    };
    let bind_kind = |kind: &terms::EffectKind| match kind {
        terms::EffectKind::LinkObjects { to, designation } => terms::EffectKind::LinkObjects {
            to: bind(*to),
            designation: *designation,
        },
        terms::EffectKind::Pair { partner } => terms::EffectKind::Pair {
            partner: bind(*partner),
        },
        kind => kind.clone(),
    };
    let [first, second, third, fourth] = &then.follow_ups;
    logic::Effect {
        kind: bind_kind(&then.kind),
        follow_ups: [
            first.as_ref().map(&bind_kind),
            second.as_ref().map(&bind_kind),
            third.as_ref().map(&bind_kind),
            fourth.as_ref().map(&bind_kind),
        ],
        then: then
            .then
            .as_deref()
            .map(|next| Box::new(performer.bind_then_source(next, source, chosen))),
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
    }
}
