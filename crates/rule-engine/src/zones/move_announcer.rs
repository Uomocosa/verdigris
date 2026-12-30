use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Commands, Entity, MessageWriter, Query, With};

use crate::Attempt;
use crate::cards;
use crate::events;
use crate::rules;
use crate::zones;

#[derive(SystemParam)]
pub struct MoveAnnouncer<'w, 's> {
    pub(crate) moves: MessageWriter<'w, Attempt<events::MoveToZone>>,
    pub(crate) in_zones: Query<'w, 's, &'static zones::InZone>,
    pub(crate) left_zones: Query<'w, 's, &'static zones::LeftZone>,
    pub(crate) owners: Query<'w, 's, &'static cards::Owner>,
    pub(crate) enters_tapped: Query<'w, 's, (), With<cards::EnteringTapped>>,
    pub(crate) zones: zones::ZoneLookup<'w, 's>,
}

#[atomic_delegates]
impl MoveAnnouncer<'_, '_> {
    #[must_use]
    pub fn enter_created_token(
        &mut self,
        commands: &mut Commands,
        token: Entity,
    ) -> zones::CreatedTokenEntering {
    }

    pub fn to_graveyard(&mut self, object: Entity, cause: rules::EventId) {}

    pub fn to_command_zone(&mut self, object: Entity, cause: rules::EventId) {}

    pub fn to_exile(
        &mut self,
        object: Entity,
        cause: rules::EventId,
        then: Option<Box<magic_vocabulary::logic::Effect>>,
    ) {
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, MessageReader};

    use crate::Attempt;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::MoveAnnouncer;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let object: Entity = *bears;
        let graveyard: Entity = game.zone_entity(p1, GRAVEYARD).unwrap();
        let cause = rules::EventId("701.17a/mill");
        game.app
            .world_mut()
            .run_system_once(move |mut announcer: MoveAnnouncer| {
                announcer.to_graveyard(object, cause);
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut moves: MessageReader<Attempt<events::MoveToZone>>| {
                    let announced: Vec<_> = moves.read().collect();
                    assert_eq!(announced.len(), 1);
                    assert_eq!(announced[0].object, object);
                    assert_eq!(announced[0].cause, cause);
                    assert_eq!(announced[0].to, graveyard);
                },
            )
            .unwrap();
        assert!(!game.card(bears).is_in(GRAVEYARD).of(p1));
        Ok(())
    }
}
