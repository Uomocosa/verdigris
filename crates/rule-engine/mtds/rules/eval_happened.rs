use bevy::prelude::Entity;
use frogmyr::Value;
use vocabulary::logic::event::Event;
use vocabulary::logic::event_args::EventArgs;

use crate::events;
use crate::players;
use crate::rules;

pub fn eval_happened<E: Event>(
    answers: &rules::Rules,
    pattern: &rules::EventPattern,
    window: rules::Window,
    event: &E,
) -> bool {
    let rules::Window::ThisTurn = window;
    let current = answers.state.single().map_or(0, |state| state.turn.number);
    let Ok(history) = answers.history.single() else {
        return false;
    };
    let mut inner = pattern;
    while let rules::EventPattern::Count { of, .. } = inner {
        inner = of;
    }
    let comparison = match pattern {
        rules::EventPattern::Count { comparison, .. } => comparison.clone(),
        _ => rules::Comparison::OrMore(1),
    };
    match inner {
        rules::EventPattern::Cast { caster } => {
            let pinned = if E::args() == events::Cast::args() {
                event.arg(events::Cast::CASTER).and_then(|value| value.player())
            } else if E::args() == events::Play::args() {
                event.arg(events::Play::PLAYER).and_then(|value| value.player())
            } else {
                None
            };
            let you = answers.resolve(rules::YOU, event).and_then(|value| value.player());
            let wanted: Vec<players::PlayerId> = pinned.map_or_else(
                || answers.players_in_game(*caster, you),
                |player| vec![player],
            );
            let mut casts = 0i32;
            for row in &history.happened_rows {
                if row.turn != current
                    || row.event != *events::Cast::ID
                    || row.arg != *events::Cast::CASTER
                {
                    continue;
                }
                let Value::Entity(bits) = row.value else {
                    continue;
                };
                if wanted.iter().any(|player| player.to_bits() == bits) {
                    casts = casts.saturating_add(1);
                }
            }
            if pinned.is_some() && E::args() == events::Cast::args() {
                casts = casts.saturating_add(1);
            }
            comparison.holds(casts)
        }
        rules::EventPattern::Died { subject } => {
            let mut deaths = 0i32;
            for row in &history.happened_rows {
                if row.turn != current
                    || row.event != *events::MoveToZone::ID
                    || row.arg != *events::MoveToZone::OBJECT
                {
                    continue;
                }
                let Value::Entity(bits) = row.value else {
                    continue;
                };
                let from_battlefield = history.was_rows.iter().any(|was| {
                    was.seq == row.seq
                        && was.entity == bits
                        && was.characteristic == "Zone"
                        && was.value == Value::Sym("Battlefield")
                });
                if !from_battlefield {
                    continue;
                }
                if answers.eval(subject, event, Some(Entity::from_bits(bits))) {
                    deaths = deaths.saturating_add(1);
                }
            }
            comparison.holds(deaths)
        }
        rules::EventPattern::Count { .. }
        | rules::EventPattern::Provided(_)
        | rules::EventPattern::Never => false,
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::PLAYER;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;

    use super::eval_happened;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        let [stacked] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        let probe = TestRule {
            attacker: *stacked,
            player: p1.id,
        };
        let candidate = events::Cast {
            spell: *stacked,
            caster: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let once = rules::cast_by(PLAYER).count().is(rules::Value(1).or_more());
                assert!(eval_happened(
                    &answers,
                    &once,
                    rules::Window::ThisTurn,
                    &probe
                ));
                let twice = rules::cast_by(PLAYER).count().is(rules::Value(2).or_more());
                assert!(!eval_happened(
                    &answers,
                    &twice,
                    rules::Window::ThisTurn,
                    &probe
                ));
                assert!(eval_happened(
                    &answers,
                    &twice,
                    rules::Window::ThisTurn,
                    &candidate
                ));
            })
            .unwrap();
        Ok(())
    }
}
