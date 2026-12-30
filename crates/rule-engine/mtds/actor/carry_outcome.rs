use crate::rules;
use crate::sdk;

pub fn carry_outcome(
    actor: &mut sdk::Actor,
    carried: (sdk::Outcome, Vec<sdk::PendingQuestion>),
    cause: rules::EventId,
) {
    let (outcome, questions) = carried;
    for question in &questions {
        actor.ask(question);
    }
    let performed_anything = outcome.actions.iter().any(|action| match action {
        sdk::Action::Put {
            objects: sdk::PutObjects::Cards(cards),
            ..
        } => !cards.is_empty(),
        sdk::Action::Put {
            objects: sdk::PutObjects::TopOf { count, .. },
            ..
        } => *count > 0,
        sdk::Action::LoseLife { .. } => false,
        _ => true,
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

    use crate::Attempt;
    use crate::events;
    use crate::rules;
    use crate::sdk::{Action, Actor, Outcome};
    use crate::testing::*;

    #[test]
    fn test_usage() {
        let (mut game, [p1, ..]) = MockGame::new([P1, P2]);
        let player = p1.id;
        game.app
            .world_mut()
            .run_system_once(move |mut actor: Actor| {
                actor.carry_outcome(
                    (
                        Outcome {
                            actions: vec![Action::LoseGame { player }],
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
