use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Entity, MessageWriter, Query, ResMut};

use crate::Attempt;
use crate::StateBasedActionsPerformed;
use crate::actions;
use crate::events;
use crate::rules;
use crate::sdk;
use crate::zones;

#[derive(SystemParam)]
pub struct Actor<'w, 's> {
    pub moves: zones::MoveAnnouncer<'w, 's>,
    pub losses: MessageWriter<'w, Attempt<events::LoseGame>>,
    pub life_losses: MessageWriter<'w, Attempt<events::LoseLife>>,
    pub asks: MessageWriter<'w, actions::Ask>,
    pub performed: ResMut<'w, StateBasedActionsPerformed>,
    pub contents: Query<'w, 's, &'static zones::ZoneContents>,
}

#[atomic_delegates]
impl Actor<'_, '_> {
    pub fn execute(&mut self, outcome: &sdk::Outcome, cause: rules::EventId) {}

    pub fn ask(&mut self, question: &sdk::PendingQuestion) {}

    pub fn carry_outcome(
        &mut self,
        carried: (sdk::Outcome, Vec<sdk::PendingQuestion>),
        cause: rules::EventId,
    ) {
    }
}

impl Actor<'_, '_> {
    pub(crate) fn objects_of(&self, objects: &sdk::PutObjects) -> Vec<Entity> {
        match objects {
            sdk::PutObjects::Cards(cards) => cards.clone(),
            sdk::PutObjects::TopOf { zone, count } => self.top_of(zone, *count),
        }
    }

    pub(crate) fn top_of(&self, zone: &sdk::ZoneDest, count: u32) -> Vec<Entity> {
        let sdk::ZoneOwner::Player(player) = zone.owner else {
            bevy::log::trace!(target: "verdigris::701.17a", ?zone, "top of a zone with no named player");
            return Vec::new();
        };
        let Some(zone_entity) = self.moves.zones.find(zone.kind, Some(player)) else {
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

    pub(crate) fn put_into(&mut self, object: Entity, zone: &sdk::ZoneDest, cause: rules::EventId) {
        match zone.kind {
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
    use crate::events;
    use crate::rules;
    use crate::sdk::prelude::{GRAVEYARD, OWNER};
    use crate::sdk::put;
    use crate::testing::*;

    use super::Actor;

    #[test]
    fn test_usage() -> TestResult {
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
        let _ = p2;
        Ok(())
    }
}
