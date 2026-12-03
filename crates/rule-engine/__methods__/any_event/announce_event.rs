use bevy::prelude::Commands;

use crate::Attempt;
use crate::rules;
use vocabulary::logic::event::Event;

pub fn announce_event<E: Event>(
    commands: &mut Commands,
    event: &E,
    applied: &[rules::ReplacementInstance],
) {
    for individual in event.individual_events() {
        if applied.is_empty() {
            commands.write_message(Attempt(individual));
        } else {
            commands.write_message(rules::ReplacedAttempt {
                event: individual,
                applied: applied.to_vec(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Commands;
    use bevy::prelude::MessageReader;

    use crate::Attempt;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let event = events::Draw {
            player: p1.id,
            amount: 2,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands| {
                rules::AnyEvent::announce_event(&mut commands, &event, &[]);
                assert_eq!(event.amount, 2);
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(move |mut attempts: MessageReader<Attempt<events::Draw>>| {
                let seen: Vec<_> = attempts.read().collect();
                assert_eq!(seen.len(), 2);
                assert!(seen.iter().all(|attempt| attempt.amount == 1));
            })
            .unwrap();
    }
}
