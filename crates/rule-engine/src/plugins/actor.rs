use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Commands, Entity, MessageWriter, Query, ResMut};
use magic_vocabulary::terms;

use crate::Attempt;
use crate::Resolve;
use crate::StateBasedActionsPerformed;
use crate::actions;
use crate::events;
use crate::players;
use crate::plugins;
use crate::rules;
use crate::zones;

#[derive(SystemParam)]
pub struct Actor<'w, 's> {
    pub moves: zones::MoveAnnouncer<'w, 's>,
    pub losses: MessageWriter<'w, Attempt<events::LoseGame>>,
    pub life_losses: MessageWriter<'w, Attempt<events::LoseLife>>,
    pub life_gains: MessageWriter<'w, Attempt<events::GainLife>>,
    pub wins: MessageWriter<'w, Attempt<events::WinGame>>,
    pub counter_removals: MessageWriter<'w, Attempt<events::RemoveCounters>>,
    pub asks: MessageWriter<'w, actions::Ask>,
    pub performed: ResMut<'w, StateBasedActionsPerformed>,
    pub contents: Query<'w, 's, &'static zones::ZoneContents>,
    pub lives: Query<'w, 's, &'static mut terms::Life>,
    pub commands: Commands<'w, 's>,
}

#[atomic_delegates]
impl Actor<'_, '_> {
    pub fn execute(&mut self, outcome: &magic_vocabulary::logic::Outcome, cause: rules::EventId) {}

    pub fn ask(&mut self, question: &plugins::PendingQuestion) {}

    pub fn carry_outcome(
        &mut self,
        carried: (
            magic_vocabulary::logic::Outcome,
            Vec<plugins::PendingQuestion>,
        ),
        cause: rules::EventId,
    ) {
    }
}

impl Actor<'_, '_> {
    pub fn per_event<E, F>(
        rule: F,
    ) -> impl FnMut(bevy::prelude::MessageReader<Resolve<E>>, Actor) -> magic_vocabulary::logic::Outcome
    where
        E: magic_vocabulary::logic::event::Event + Clone + Send + Sync + 'static,
        F: FnMut(E) -> magic_vocabulary::logic::Outcome + Send + Sync + 'static,
    {
        let mut rule = rule;
        move |mut resolves: bevy::prelude::MessageReader<Resolve<E>>,
              mut actor: Actor|
              -> magic_vocabulary::logic::Outcome {
            let events: Vec<E> = resolves.read().map(|resolve| (**resolve).clone()).collect();
            let mut outcomes = Vec::new();
            for event in events {
                outcomes.push(rule(event));
            }
            let combined: magic_vocabulary::logic::Outcome = outcomes.into_iter().collect();
            actor.execute(&combined, E::ID);
            combined
        }
    }

    pub(crate) fn objects_of(&self, objects: &magic_vocabulary::logic::PutObjects) -> Vec<Entity> {
        match objects {
            magic_vocabulary::logic::PutObjects::Cards(cards) => cards.clone(),
            magic_vocabulary::logic::PutObjects::TopOf { zone, count } => self.top_of(zone, *count),
        }
    }

    pub(crate) fn top_of(&self, zone: &magic_vocabulary::terms::Zone, count: u32) -> Vec<Entity> {
        let Some(player) = Self::player_of(zone) else {
            bevy::log::trace!(target: "verdigris::701.17a", ?zone, "top of a zone with no named player");
            return Vec::new();
        };
        let Some(zone_entity) = self.moves.zones.find(zones::ZoneName::from(*zone), Some(player))
        else {
            return Vec::new();
        };
        self.contents.get(zone_entity).map_or_else(
            |_| Vec::new(),
            |contents| {
                contents
                    .iter()
                    .copied()
                    .take(usize::try_from(count).unwrap_or(usize::MAX))
                    .collect()
            },
        )
    }

    pub(crate) const fn player_of(
        zone: &magic_vocabulary::terms::Zone,
    ) -> Option<players::PlayerId> {
        let magic_vocabulary::terms::Zone::Owned {
            of:
                magic_vocabulary::terms::Subject::One(magic_vocabulary::terms::ArgRef::Entity(entity)),
            ..
        } = zone
        else {
            return None;
        };
        Some(players::PlayerId(*entity))
    }

    pub(crate) fn put_into(
        &mut self,
        object: Entity,
        zone: &magic_vocabulary::terms::Zone,
        cause: rules::EventId,
    ) {
        let kind: zones::ZoneName = (*zone).into();
        match kind {
            zones::ZoneName::Graveyard => self.moves.to_graveyard(object, cause),
            zones::ZoneName::Exile => self.moves.to_exile(object, cause, None),
            zones::ZoneName::Command => self.moves.to_command_zone(object, cause),
            kind => {
                bevy::log::trace!(target: "verdigris::400.6", ?object, ?kind, "an SDK put into a zone the announcer cannot reach is not carried out");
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
    use crate::Resolve;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::prelude::{GRAVEYARD, OWNER, put};

    use super::Actor;

    #[test]
    fn test_usage() -> TestResult {
        fn lose_life(loss: events::LoseLife) -> magic_vocabulary::logic::Outcome {
            let events::LoseLife {
                player,
                amount,
                then,
                ..
            } = loss;
            drop(then);
            player.life().decrease(amount)
        }
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS]),
            P2.library([GRIZZLY_BEARS, FOREST]),
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let object: Entity = *bears;
        let outcome = put(vec![object]).into(GRAVEYARD.of(OWNER));
        let cause = rules::EventId("701.17a/mill");
        game.app
            .world_mut()
            .run_system_once(move |mut actor: Actor| {
                actor.execute(&outcome, cause);
                assert_eq!(outcome.actions.len(), 1);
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
        game.app.world_mut().write_message(Resolve(events::LoseLife::by(p1.id, 3)));
        game.app.world_mut().run_system_once(Actor::per_event(lose_life)).unwrap();
        assert_eq!(game.life(p1), 17);
        let _ = p2;
        Ok(())
    }
}
