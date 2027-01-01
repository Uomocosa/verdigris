use magic_vocabulary::logic::ComponentIdentity as _;
use magic_vocabulary::logic::event::Event as _;
use magic_vocabulary::logic::{Action, Outcome};
use magic_vocabulary::terms;

use crate::Attempt;
use crate::cards;
use crate::events;
use crate::players;
use crate::plugins;
use crate::rules;

pub fn execute(actor: &mut plugins::Actor, outcome: &Outcome, cause: rules::EventId) {
    for action in &outcome.actions {
        match action {
            Action::Put { objects, zone } => {
                for object in actor.objects_of(objects) {
                    actor.put_into(object, zone, cause);
                }
            }
            Action::Event { event } if event.id == events::LoseGame::ID => {
                if let Some(player) = event.player() {
                    actor.losses.write(Attempt(events::LoseGame { player }));
                }
            }
            Action::Event { event } if event.id == events::LoseLife::ID => {
                if let (Some(player), Some(amount)) = (event.player(), event.amount()) {
                    let mut loss = events::LoseLife::by(player, amount);
                    loss.cause = cause;
                    loss.controller = player;
                    actor.life_losses.write(Attempt(loss));
                }
            }
            Action::Event { event } if event.id == events::GainLife::ID => {
                if let (Some(player), Some(amount)) = (event.player(), event.amount()) {
                    actor.life_gains.write(Attempt(events::GainLife { player, amount }));
                }
            }
            Action::Event { event } if event.id == events::RemoveCounters::ID => {
                let recipient = event
                    .arg(events::RemoveCounters::RECIPIENT)
                    .and_then(magic_vocabulary::logic::ArgValue::entity);
                let kind = event
                    .arg(events::RemoveCounters::KIND)
                    .and_then(magic_vocabulary::logic::ArgValue::counter);
                if let (Some(recipient), Some(kind), Some(amount)) =
                    (recipient, kind, event.amount())
                {
                    actor.counter_removals.write(Attempt(events::RemoveCounters {
                        recipient,
                        kind,
                        amount,
                        cause,
                    }));
                }
            }
            Action::Event { event } if event.id == events::WinGame::ID => {
                if let Some(player) = event.player() {
                    actor.wins.write(Attempt(events::WinGame { player }));
                }
            }
            Action::Event { event } => {
                bevy::log::trace!(target: "verdigris::plugin", id = ?event.id, "an event by id the host does not carry yet is not announced");
            }
            Action::ChangeNumber {
                subject,
                number,
                delta,
            } if *number == terms::Life::ID => {
                if let Ok(mut life) = actor.lives.get_mut(*subject) {
                    *life = terms::Life((**life).saturating_add(*delta));
                }
            }
            Action::ChangeNumber { number, .. } => {
                bevy::log::trace!(target: "verdigris::plugin", ?number, "a number change the host does not carry yet is not applied");
            }
            Action::Becomes {
                subject,
                state,
                held,
            } if *state == terms::Tapped::ID => {
                if *held {
                    actor.commands.entity(*subject).insert(cards::Tapped);
                } else {
                    actor.commands.entity(*subject).remove::<cards::Tapped>();
                }
            }
            Action::Becomes {
                subject,
                state,
                held,
            } if *state == terms::DefendingPlayer::ID => {
                if *held {
                    actor.commands.entity(*subject).insert(players::DefendingPlayer);
                } else {
                    actor.commands.entity(*subject).remove::<players::DefendingPlayer>();
                }
            }
            Action::Becomes { state, .. } => {
                bevy::log::trace!(target: "verdigris::plugin", ?state, "a state change the host does not carry yet is not applied");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, MessageReader};
    use magic_vocabulary::logic::ComponentIdentity as _;
    use magic_vocabulary::logic::Outcome;
    use magic_vocabulary::prelude::{GRAVEYARD, put, top};

    use crate::Attempt;
    use crate::HAND;
    use crate::events;
    use crate::players;
    use crate::plugins::Actor;
    use crate::rules;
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
        let event_outcome = Outcome {
            actions: vec![magic_vocabulary::logic::Action::lose_life(p2.id, 2)],
        };
        let number_outcome = p1.id.life().decrease(3);
        let state_outcome = Outcome {
            actions: vec![magic_vocabulary::logic::Action::becomes(
                object,
                magic_vocabulary::terms::Tapped::ID,
                true,
            )],
        };
        game.app
            .world_mut()
            .run_system_once(move |mut actor: Actor| {
                execute(&mut actor, &event_outcome, cause);
                execute(&mut actor, &number_outcome, cause);
                execute(&mut actor, &state_outcome, cause);
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut losses: MessageReader<Attempt<events::LoseLife>>| {
                    assert!(losses.read().any(|loss| loss.player == p2.id && loss.amount == 2));
                },
            )
            .unwrap();
        assert_eq!(game.life(p1), 17);
        let _: Outcome = Outcome::nothing();
        Ok(())
    }
}
