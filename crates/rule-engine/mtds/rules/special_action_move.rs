use bevy::prelude::Entity;

use crate::events;
use crate::players;
use crate::rules;
use crate::zones;
use magic_vocabulary::terms;

pub fn special_action_move(
    answers: &rules::Rules,
    card: Entity,
    player: players::PlayerId,
    cause: rules::EventId,
    keyword: magic_vocabulary::terms::KeywordId,
) -> Option<rules::SpecialActionMove> {
    let definition = answers.definitions.get(card).ok()?;
    let action = definition.special_action_for(keyword)?;
    if !action.cost.parts.is_empty() {
        bevy::log::trace!(
            target: "verdigris::116.2",
            ?card,
            "116.2: a special action with a non-mana cost part is not run by the generic rule"
        );
        return None;
    }
    let from = answers.in_zone.get(card).ok().map(|zone| **zone);
    let mut designations = Vec::new();
    let mut to_walk = vec![&action.effect];
    while let Some(effect) = to_walk.pop() {
        if let terms::EffectKind::BecomeDesignation(designation) = &effect.kind {
            designations.push(*designation);
        }
        for follow_up in effect.follow_ups.iter().flatten() {
            if let terms::EffectKind::BecomeDesignation(designation) = follow_up {
                designations.push(*designation);
            }
        }
        if let Some(then) = &effect.then {
            to_walk.push(then);
        }
    }
    let (to, counters) = match &action.effect.kind {
        terms::EffectKind::Exile => (
            answers.zones.find(zones::ZoneName::Exile, None)?,
            Vec::new(),
        ),
        terms::EffectKind::PutIntoZone {
            zone,
            counters,
            from: effect_from,
            ..
        } => {
            if let Some(name) = effect_from
                && let Some(from_entity) = from
                && !answers.zones.contains(*name, from_entity)
            {
                return None;
            }
            let to = match terms::ZoneName::from(*zone) {
                zones::ZoneName::Exile => answers.zones.find(zones::ZoneName::Exile, None)?,
                zones::ZoneName::Hand => answers.zones.find(zones::ZoneName::Hand, Some(player))?,
                _ => return None,
            };
            let counters = counters
                .iter()
                .map(|counter| {
                    let count = match counter.count {
                        terms::Amount::Fixed(count) => terms::Amount::Fixed(count),
                        terms::Amount::SignedFixed(count) => {
                            terms::Amount::Fixed(u32::try_from(count).ok()?)
                        }
                        _ => return None,
                    };
                    Some(terms::CounterAmount {
                        count,
                        kind: counter.kind,
                    })
                })
                .collect::<Option<Vec<terms::CounterAmount>>>()?;
            (to, counters)
        }
        _ => return None,
    };
    let mut designations = designations.into_iter();
    let then = designations.next().map(|first| {
        let mark = |designation: terms::Designation| {
            magic_vocabulary::card_text::becomes(designation).object_from(
                terms::ArgRef::NewObjectIn {
                    object: events::MoveToZone::OBJECT,
                    zone: events::MoveToZone::TO,
                },
            )
        };
        designations.fold(mark(first), |so_far, designation| {
            so_far & mark(designation)
        })
    });
    Some(rules::SpecialActionMove {
        cost: action.cost.mana,
        movement: events::MoveToZone {
            exiled_by: None,
            object: card,
            to,
            from,
            cause,
            counters,
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: then.map(Box::new),
        },
    })
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::mana;
    use crate::testing::*;

    use super::special_action_move;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([SAW_IT_COMING]).mana_pool(mana![2]), P2]);
        let [saw] = game.player(p1).cards_in(HAND).exactly::<1>(SAW_IT_COMING)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            let planned = special_action_move(
                &answers.rules,
                *saw,
                p1.id,
                magic_vocabulary::terms::EventId("702.143a/foretell"),
                magic_vocabulary::terms::KeywordId("702.143a/foretell"),
            )
            .expect("702.143a: the foretell special action plans its exile move");
            assert_eq!(
                planned.cost,
                magic_vocabulary::cost![2],
                "116.2h: pay {{2}}"
            );
            let then = planned.movement.then.expect("face down and foretold marks");
            assert!(
                format!("{then:?}").contains("702.143c/foretold"),
                "702.143a: becomes a foretold card, got {then:?}"
            );
        })
        .unwrap();
        Ok(())
    }
}
