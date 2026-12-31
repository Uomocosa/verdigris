use magic_vocabulary::logic::event::Event as _;
use magic_vocabulary::logic::{Action, Outcome, PutObjects};

use crate::plugins;
use crate::rules;

pub fn carry_outcome(
    actor: &mut plugins::Actor,
    carried: (Outcome, Vec<plugins::PendingQuestion>),
    cause: rules::EventId,
) {
    let (outcome, questions) = carried;
    for question in &questions {
        actor.ask(question);
    }
    let performed_anything = outcome.actions.iter().any(|action| match action {
        Action::Put {
            objects: PutObjects::Cards(cards),
            ..
        } => !cards.is_empty(),
        Action::Put {
            objects: PutObjects::TopOf { count, .. },
            ..
        } => *count > 0,
        Action::Event { event } => event.id != magic_vocabulary::events::LoseLife::ID,
        Action::ChangeNumber { delta, .. } => *delta != 0,
        Action::Becomes { .. } => true,
    });
    actor.execute(&outcome, cause);
    if performed_anything {
        **actor.performed = true;
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, MessageReader};
    use magic_vocabulary::logic::{Action, Outcome};

    use crate::Attempt;
    use crate::events;
    use crate::plugins::Actor;
    use crate::rules;
    use crate::testing::*;

    use super::carry_outcome;

    #[test]
    fn test_usage() {
        let (mut game, [p1, ..]) = MockGame::new([P1, P2]);
        let player = p1.id;
        game.app
            .world_mut()
            .run_system_once(move |mut actor: Actor| {
                carry_outcome(
                    &mut actor,
                    (
                        Outcome {
                            actions: vec![Action::lose_game(player)],
                        },
                        Vec::new(),
                    ),
                    rules::EventId("704.5a/zero-life"),
                );
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut losses: MessageReader<Attempt<events::LoseGame>>| {
                    assert!(losses.read().any(|loss| loss.player == player));
                },
            )
            .unwrap();
        let _ = Entity::PLACEHOLDER;
    }
}
