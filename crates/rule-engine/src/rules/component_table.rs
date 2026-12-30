use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{Component, Entity, EntityRef};
use vocabulary::logic;
use vocabulary::logic::entity_component::EntityComponent;
use vocabulary::terms;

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

#[rustfmt::skip]
impl ComponentTable {
    pub(crate) const ENTRIES: &[rules::ComponentTableEntry] = &[
        rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::Attacking>().id, has: Self::has_of::<cards::Attacking>, targets: None }, rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::Bestowed>().id, has: Self::has_of::<cards::Bestowed>, targets: None }, rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::Blocked>().id, has: Self::has_of::<cards::Blocked>, targets: None },
        rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::CardDefinition>().id, has: Self::has_of::<cards::CardDefinition>, targets: None }, rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::ChosenToAttack>().id, has: Self::has_of::<cards::ChosenToAttack>, targets: None }, rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::Commander>().id, has: Self::has_of::<cards::Commander>, targets: None },
        rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::Creature>().id, has: Self::has_of::<cards::Creature>, targets: None }, rules::ComponentTableEntry { id: logic::ComponentRef::of::<players::DefendingPlayer>().id, has: Self::has_of::<players::DefendingPlayer>, targets: None }, rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::FaceDown>().id, has: Self::has_of::<cards::FaceDown>, targets: None },
        rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::OnBattlefield>().id, has: Self::has_of::<cards::OnBattlefield>, targets: None }, rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::PhasedOut>().id, has: Self::has_of::<cards::PhasedOut>, targets: None }, rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::PhasedOutIndirectly>().id, has: Self::has_of::<cards::PhasedOutIndirectly>, targets: None },
        rules::ComponentTableEntry { id: logic::ComponentRef::of::<players::Player>().id, has: Self::has_of::<players::Player>, targets: None }, rules::ComponentTableEntry { id: logic::ComponentRef::of::<players::Speed>().id, has: Self::has_of::<players::Speed>, targets: None }, rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::SummoningSick>().id, has: Self::has_of::<cards::SummoningSick>, targets: None },
        rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::Tapped>().id, has: Self::has_of::<cards::Tapped>, targets: None }, rules::ComponentTableEntry { id: logic::ComponentRef::of::<cards::Token>().id, has: Self::has_of::<cards::Token>, targets: None }, rules::ComponentTableEntry { id: logic::ComponentRef::of::<effects::RegenerationShield>().id, has: Self::has_of::<effects::RegenerationShield>, targets: None },
        rules::ComponentTableEntry { id: logic::ComponentRef::relation::<cards::Band>().id, has: Self::has_of::<cards::Band>, targets: Some(Self::targets_of::<cards::Band>) }, rules::ComponentTableEntry { id: logic::ComponentRef::relation::<cards::BlockedBy>().id, has: Self::has_of::<cards::BlockedBy>, targets: Some(Self::targets_of::<cards::BlockedBy>) }, rules::ComponentTableEntry { id: logic::ComponentRef::relation::<cards::Blocking>().id, has: Self::has_of::<cards::Blocking>, targets: Some(Self::targets_of::<cards::Blocking>) },
        rules::ComponentTableEntry { id: logic::ComponentRef::relation::<cards::Controller>().id, has: Self::has_of::<cards::Controller>, targets: Some(Self::targets_of::<cards::Controller>) }, rules::ComponentTableEntry { id: logic::ComponentRef::relation::<cards::Enchanting>().id, has: Self::has_of::<cards::Enchanting>, targets: Some(Self::targets_of::<cards::Enchanting>) }, rules::ComponentTableEntry { id: logic::ComponentRef::relation::<cards::LinkedObjects>().id, has: Self::has_of::<cards::LinkedObjects>, targets: Some(Self::targets_of::<cards::LinkedObjects>) },
        rules::ComponentTableEntry { id: logic::ComponentRef::relation::<cards::MergedComponents>().id, has: Self::has_of::<cards::MergedComponents>, targets: Some(Self::targets_of::<cards::MergedComponents>) }, rules::ComponentTableEntry { id: logic::ComponentRef::relation::<cards::Owner>().id, has: Self::has_of::<cards::Owner>, targets: Some(Self::targets_of::<cards::Owner>) }, rules::ComponentTableEntry { id: logic::ComponentRef::relation::<cards::PairedWith>().id, has: Self::has_of::<cards::PairedWith>, targets: Some(Self::targets_of::<cards::PairedWith>) },
    ];

    pub(crate) fn lookup(id: terms::ComponentId) -> Option<&'static rules::ComponentTableEntry> { Self::ENTRIES.iter().find(|entry| entry.id == id) }

    pub(crate) fn has_of<C: Component>(entity: &EntityRef<'_>) -> bool { entity.contains::<C>() }

    pub(crate) fn targets_of<C: EntityComponent>(entity: &EntityRef<'_>) -> Option<Vec<Entity>> { entity.get::<C>().map(EntityComponent::targets) }


}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::effects;
    use crate::players;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::terms;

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
    fn every_named_component_is_in_the_table_once() {
        let named: &[terms::ComponentId] = &[
            rules::ComponentRef::of::<cards::Attacking>().id,
            rules::ComponentRef::of::<cards::Bestowed>().id,
            rules::ComponentRef::of::<cards::Blocked>().id,
            rules::ComponentRef::of::<cards::CardDefinition>().id,
            rules::ComponentRef::of::<cards::ChosenToAttack>().id,
            rules::ComponentRef::of::<cards::Commander>().id,
            rules::ComponentRef::of::<cards::Creature>().id,
            rules::ComponentRef::of::<players::DefendingPlayer>().id,
            rules::ComponentRef::of::<cards::FaceDown>().id,
            rules::ComponentRef::of::<cards::OnBattlefield>().id,
            rules::ComponentRef::of::<cards::PhasedOut>().id,
            rules::ComponentRef::of::<cards::PhasedOutIndirectly>().id,
            rules::ComponentRef::of::<players::Player>().id,
            rules::ComponentRef::of::<players::Speed>().id,
            rules::ComponentRef::of::<cards::SummoningSick>().id,
            rules::ComponentRef::of::<cards::Tapped>().id,
            rules::ComponentRef::of::<cards::Token>().id,
            rules::ComponentRef::of::<effects::RegenerationShield>().id,
            rules::ComponentRef::relation::<cards::Band>().id,
            rules::ComponentRef::relation::<cards::BlockedBy>().id,
            rules::ComponentRef::relation::<cards::Blocking>().id,
            rules::ComponentRef::relation::<cards::Controller>().id,
            rules::ComponentRef::relation::<cards::Enchanting>().id,
            rules::ComponentRef::relation::<cards::LinkedObjects>().id,
            rules::ComponentRef::relation::<cards::MergedComponents>().id,
            rules::ComponentRef::relation::<cards::Owner>().id,
            rules::ComponentRef::relation::<cards::PairedWith>().id,
        ];
        for id in named {
            assert!(
                ComponentTable::lookup(*id).is_some(),
                "component {id:?} is named by a condition but has no table entry"
            );
        }
        assert_eq!(named.len(), ComponentTable::ENTRIES.len());
        let mut ids: Vec<&str> = ComponentTable::ENTRIES.iter().map(|entry| *entry.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(
            ids.len(),
            ComponentTable::ENTRIES.len(),
            "no two entries share an id"
        );
    }
}
