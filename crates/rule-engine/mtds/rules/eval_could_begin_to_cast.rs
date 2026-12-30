use bevy::prelude::Entity;
use magic_vocabulary::logic::event::Event;

use crate::events;
use crate::players;
use crate::rules;
use crate::turns;

pub fn eval_could_begin_to_cast<E: Event>(
    answers: &rules::Rules,
    event: &E,
    viewpoint: Option<Entity>,
    look_back: bool,
) -> bool {
    let Some(card) = viewpoint else {
        return false;
    };
    let holder = answers
        .resolve(rules::ArgRef::from(rules::YOU), event)
        .and_then(|value| value.entity().or_else(|| value.player().map(|player| *player)));
    let Some(holder) = holder else {
        return false;
    };
    let cast = events::Cast {
        spell: card,
        caster: players::PlayerId(holder),
    };
    let waived = answers.waived(
        &cast,
        rules::Target::Restriction(events::cast::SORCERY_TIMING),
        false,
        None,
    );
    answers.eval_card_type(
        magic_vocabulary::terms::CardType::Instant,
        Some(card),
        look_back,
    ) || waived
        || (answers.state.single().is_ok_and(|state| {
            *state.turn.active == holder
                && matches!(
                    state.turn.step,
                    turns::Step::PrecombatMain | turns::Step::PostcombatMain
                )
        }) && answers.eval_stack_empty())
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::eval_could_begin_to_cast;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([ANCESTRAL_VISION]), P2]);
        let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;
        let event = events::Suspend {
            card: *vision,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    eval_could_begin_to_cast(&answers, &event, Some(*vision), false),
                    "702.62a: own main phase, empty stack — could begin to cast by timing"
                );
                let opponents = events::Suspend {
                    card: *vision,
                    player: p2.id,
                };
                assert!(
                    !eval_could_begin_to_cast(&answers, &opponents, Some(*vision), false),
                    "702.62a: on an opponent's turn a sorcery-speed card could not begin"
                );
            })
            .unwrap();
        Ok(())
    }
}
