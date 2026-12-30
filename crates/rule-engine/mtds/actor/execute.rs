use bevy::prelude::Entity;

use crate::rules;
use crate::sdk::{Action, Actor, Outcome};

pub fn execute(actor: &mut Actor, outcome: &Outcome, cause: rules::EventId) {
    for action in outcome.iter() {
        match action {
            Action::PutInGraveyard { card } => {
                actor.moves.to_graveyard(Entity::from_bits(**card), cause);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, MessageReader};

    use crate::Attempt;
    use crate::HAND;
    use crate::events;
    use crate::rules;
    use crate::sdk;
    use crate::sdk::{Action, CardId, Outcome};
    use crate::testing::*;

    use super::execute;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let object: Entity = *bears;
        let outcome = Outcome {
            actions: vec![Action::PutInGraveyard {
                card: CardId(object.to_bits()),
            }],
        };
        let cause = rules::EventId("701.17a/mill");
        let outcome_arg = outcome.clone();
        game.app
            .world_mut()
            .run_system_once(move |mut actor: sdk::Actor| {
                execute(&mut actor, &outcome, cause);
            })
            .unwrap();
        assert_eq!(outcome_arg.len(), 1);
        game.app
            .world_mut()
            .run_system_once(
                move |mut moves: MessageReader<Attempt<events::MoveToZone>>| {
                    assert!(
                        moves.read().any(|move_| move_.object == object && move_.cause == cause)
                    );
                },
            )
            .unwrap();
        Ok(())
    }
}
