use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Commands, Entity, Query};
use derive_more::Deref;

use crate::cards;
use crate::events;
use crate::players;
use crate::zones;

#[derive(Clone, Copy, SystemParam, Deref)]
pub struct ZoneLookup<'w, 's>(
    Query<
        'w,
        's,
        (
            Entity,
            &'static zones::ZoneName,
            Option<&'static cards::Owner>,
        ),
    >,
);

#[rustfmt::skip]
impl ZoneLookup<'_, '_> {
    #[must_use]
    pub fn contains(&self, zone: impl Into<zones::ZoneName>, card_zone: Entity) -> bool { self.get(card_zone).is_ok_and(|(_, found_zone, _)| *found_zone == zone.into()) }
}

#[atomic_delegates]
impl ZoneLookup<'_, '_> {
    pub fn enter_battlefield(
        &self,
        commands: &mut Commands,
        event: &events::MoveToZone,
        definition: &cards::CardDefinition,
        owner: cards::Owner,
        controller: cards::Controller,
        token: Option<cards::Token>,
        enchanting: Option<cards::Enchanting>,
        battlefield: Entity,
        world_since: cards::WorldSince,
    ) -> Entity {
    }

    #[must_use]
    pub fn find(
        &self,
        zone: impl Into<zones::ZoneName>,
        owner: Option<players::PlayerId>,
    ) -> Option<Entity> {
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::testing::*;
    use crate::{BATTLEFIELD, HAND};

    use super::ZoneLookup;
    use crate::zones;

    #[test]
    fn test_usage() {
        let (mut game, [p1, ..]) = MockGame::new([P1, P2]);
        let battlefield = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let hand = game.zone_entity(p1, HAND).unwrap();
        game.app
            .world_mut()
            .run_system_once(move |zones: ZoneLookup| {
                assert!(zones.contains(zones::ZoneName::Battlefield, battlefield));
                assert!(!zones.contains(zones::ZoneName::Hand, battlefield));
                assert_eq!(zones.find(zones::ZoneName::Hand, Some(p1.id)), Some(hand));
                assert_eq!(
                    zones.find(zones::ZoneName::Battlefield, Some(p1.id)),
                    Some(battlefield)
                );
            })
            .unwrap();
    }
}
