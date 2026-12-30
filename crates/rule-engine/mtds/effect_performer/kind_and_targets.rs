use bevy::prelude::Entity;

use crate::BATTLEFIELD;
use crate::rules;
use vocabulary::logic;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn kind_and_targets<E: Event>(
    performer: &rules::EffectPerformer,
    kind: terms::EffectKind,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
    permanent_target: Option<Entity>,
) -> Option<(terms::EffectKind, Vec<Option<Entity>>)> {
    match kind {
        terms::EffectKind::Each(filter, affected_effect) => {
            if matches!(&*filter, logic::Condition::IsOneOfThesePlayers(_)) {
                bevy::log::warn!(
                    target: "verdigris::effect",
                    filter = ?filter,
                    "a verb for objects was given a group of players; it acts on no object"
                );
            }
            Some((
                (*affected_effect).clone(),
                context
                    .answers
                    .entities
                    .iter()
                    .filter(|entity| {
                        context
                            .answers
                            .in_zone
                            .get(entity.id())
                            .is_ok_and(|zone| context.answers.zones.contains(BATTLEFIELD, **zone))
                            && context.answers.eval(&filter, context.event, Some(entity.id()))
                    })
                    .map(|entity| Some(entity.id()))
                    .collect(),
            ))
        }
        terms::EffectKind::Modes(_) => {
            bevy::log::debug!(
                target: "verdigris::700.2",
                "a modal effect reached the performer; resolution must follow its chosen modes first"
            );
            None
        }
        terms::EffectKind::MayOrElse { .. } => {
            bevy::log::debug!(
                target: "verdigris::608.2d",
                "a may-or-else reached the performer; resolution must pick its branch first"
            );
            None
        }
        terms::EffectKind::PutIntoZone { .. }
            if effect.object == Some(terms::ArgRef::ExiledByPair) =>
        {
            Some((
                kind.clone(),
                performer
                    .referenced_objects(context, &terms::ArgRef::ExiledByPair)
                    .into_iter()
                    .map(Some)
                    .collect(),
            ))
        }
        kind => Some((
            kind.clone(),
            performer.lasting_targets_for_created_objects(&kind, effect, context, permanent_target),
        )),
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;
    use vocabulary::terms;

    use super::kind_and_targets;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let player = p1.id;
        let event = events::Draw {
            drawn: Vec::new(),
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                let each = kind_and_targets(
                    &rules::EffectPerformer,
                    terms::EffectKind::Each(
                        effects::creature(),
                        Box::new(terms::EffectKind::Untap),
                    ),
                    &effects::draw(1),
                    &context,
                    None,
                );
                assert_eq!(each, Some((terms::EffectKind::Untap, vec![Some(*bears)])));
                let plain = kind_and_targets(
                    &rules::EffectPerformer,
                    terms::EffectKind::Untap,
                    &effects::draw(1),
                    &context,
                    Some(*bears),
                );
                assert_eq!(plain, Some((terms::EffectKind::Untap, vec![Some(*bears)])));
                let put_kind = terms::EffectKind::PutIntoZone {
                    zone: terms::Zone::Exile,
                    counters: Vec::new(),
                    from: None,
                    tapped: false,
                    enters_face: None,
                    library_position: None,
                };
                let mut put = effects::draw(1);
                put.kind = put_kind.clone();
                put.object = Some(terms::ArgRef::ExiledByPair);
                let put = kind_and_targets(
                    &rules::EffectPerformer,
                    put_kind.clone(),
                    &put,
                    &context,
                    Some(*bears),
                );
                assert_eq!(
                    put,
                    Some((put_kind, Vec::new())),
                    "607.3: a put of the cards exiled with this object targets each of them (none here), not the first only"
                );
            })
            .unwrap();
        Ok(())
    }
}
