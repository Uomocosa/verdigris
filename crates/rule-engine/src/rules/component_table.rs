use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{Component, Entity, EntityRef};
use magic_vocabulary::logic;
use magic_vocabulary::logic::entity_component::EntityComponent;
use magic_vocabulary::terms;

use crate::cards;
use crate::effects;
use crate::players;
use crate::rules;

pub struct ComponentTable;

#[atomic_delegates]
impl ComponentTable {
    pub fn has(id: terms::ComponentId, entity: &EntityRef<'_>) -> bool {}

    pub fn targets(id: terms::ComponentId, entity: &EntityRef<'_>) -> Option<Vec<Entity>> {}
}

#[atomic_delegates]
impl ComponentTable {
    pub(crate) const fn state<C: logic::ComponentIdentity>() -> rules::ComponentTableEntry {}

    pub(crate) const fn relation<C: EntityComponent>() -> rules::ComponentTableEntry {}
}

#[rustfmt::skip]
impl ComponentTable {
    pub(crate) const ENTRIES: &[rules::ComponentTableEntry] = &[
        Self::state::<cards::Attacking>(),
        Self::state::<cards::Bestowed>(),
        Self::state::<cards::Blocked>(),
        Self::state::<cards::CardDefinition>(),
        Self::state::<cards::ChosenToAttack>(),
        Self::state::<cards::Commander>(),
        Self::state::<cards::Creature>(),
        Self::state::<players::DefendingPlayer>(),
        Self::state::<cards::FaceDown>(),
        Self::state::<cards::OnBattlefield>(),
        Self::state::<cards::PhasedOut>(),
        Self::state::<cards::PhasedOutIndirectly>(),
        Self::state::<players::Player>(),
        Self::state::<players::Speed>(),
        Self::state::<cards::SummoningSick>(),
        Self::state::<cards::Tapped>(),
        Self::state::<cards::Token>(),
        Self::state::<effects::RegenerationShield>(),
        Self::relation::<cards::Band>(),
        Self::relation::<cards::BlockedBy>(),
        Self::relation::<cards::Blocking>(),
        Self::relation::<cards::Controller>(),
        Self::relation::<cards::Enchanting>(),
        Self::relation::<cards::LinkedObjects>(),
        Self::relation::<cards::MergedComponents>(),
        Self::relation::<cards::Owner>(),
        Self::relation::<cards::PairedWith>(),
    ];

    pub(crate) fn lookup(id: terms::ComponentId) -> Option<&'static rules::ComponentTableEntry> {
        Self::ENTRIES.iter().find(|entry| entry.id == id)
    }

    pub(crate) fn has_of<C: Component>(entity: &EntityRef<'_>) -> bool {
        entity.contains::<C>()
    }

    pub(crate) fn targets_of<C: EntityComponent>(entity: &EntityRef<'_>) -> Option<Vec<Entity>> {
        entity.get::<C>().map(EntityComponent::targets)
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::ComponentTable;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield_tapped([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let bears = answers.entities.get(*bears).unwrap();
                assert!(ComponentTable::has(
                    rules::ComponentRef::of::<cards::Tapped>().id,
                    &bears
                ));
                assert!(!ComponentTable::has(
                    rules::ComponentRef::of::<cards::Token>().id,
                    &bears
                ));
                assert_eq!(
                    ComponentTable::targets(
                        rules::ComponentRef::relation::<cards::Controller>().id,
                        &bears
                    ),
                    Some(vec![*p1])
                );
                assert_eq!(
                    ComponentTable::targets(
                        rules::ComponentRef::relation::<cards::Owner>().id,
                        &bears
                    ),
                    Some(vec![*p1])
                );
                assert!(!ComponentTable::has(
                    terms::ComponentId("no_such_component"),
                    &bears
                ));
                assert_eq!(
                    ComponentTable::targets(terms::ComponentId("no_such_component"), &bears),
                    None
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn no_two_entries_share_an_id_and_an_unknown_id_is_an_error() {
        let mut ids: Vec<&str> = ComponentTable::ENTRIES.iter().map(|entry| *entry.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(
            ids.len(),
            ComponentTable::ENTRIES.len(),
            "no two entries share an id"
        );
        assert!(
            ComponentTable::lookup(terms::ComponentId("no_such_component")).is_none(),
            "an unknown id has no table entry"
        );
    }

    #[test]
    fn every_datalog_state_has_a_component_table_entry() {
        for state in magic_vocabulary::datalog::constants::DATALOG_STATES {
            assert!(
                ComponentTable::lookup(*state).is_some(),
                "datalog state {state:?} has no component table entry"
            );
        }
    }
}
