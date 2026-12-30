use magic_vocabulary::logic::{Action, Outcome};

use crate::Attempt;
use crate::events;
use crate::rules;
use crate::sdk;

pub fn execute(actor: &mut sdk::Actor, outcome: &Outcome, cause: rules::EventId) {
    for action in &outcome.actions {
        match action {
            Action::Put { objects, zone } => {
                for object in actor.objects_of(objects) {
                    actor.put_into(object, zone, cause);
                }
            }
            Action::LoseGame { player } => {
                actor.losses.write(Attempt(events::LoseGame { player: *player }));
            }
            Action::LoseLife { player, amount } => {
                actor.life_losses.write(Attempt(events::LoseLife::by(*player, *amount)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, MessageReader};
    use magic_vocabulary::logic::Outcome;
    use magic_vocabulary::prelude::{GRAVEYARD, put, top};

    use crate::Attempt;
    use crate::HAND;
    use crate::events;
    use crate::players;
    use crate::rules;
    use crate::sdk::Actor;
    use crate::testing::*;

    use super::execute;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS]),
            P2.library([GRIZZLY_BEARS, FOREST]),
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let object: Entity = *bears;
        let outcome = put(vec![object])
            .into(GRAVEYARD.of(players::PlayerId(Entity::from_bits(p1.id.to_bits()))));
        let cause = rules::EventId("701.17a/mill");
        game.app
            .world_mut()
            .run_system_once(move |mut actor: Actor| {
                execute(&mut actor, &outcome, cause);
                assert_eq!(outcome.actions.len(), 1);
            })
            .unwrap();
        let top_outcome =
            put(top(1).of(magic_vocabulary::LIBRARY.of(p2.id))).into(GRAVEYARD.of(p2.id));
        game.app
            .world_mut()
            .run_system_once(move |mut actor: Actor| {
                execute(&mut actor, &top_outcome, cause);
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut moves: MessageReader<Attempt<events::MoveToZone>>| {
                    assert!(moves.read().any(|move_| move_.object == object));
                },
            )
            .unwrap();
        let _: Outcome = Outcome::nothing();
        Ok(())
    }
}
