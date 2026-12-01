use std::any::TypeId;

use bevy::prelude::{Component, Entity, EntityRef};

use crate::cards;
use crate::datalog;
use crate::rules::traits::entity_component::EntityComponent;

type ReadTargets = for<'a> fn(&'a EntityRef<'a>) -> Option<Vec<Entity>>;

#[derive(Clone, Copy)]
pub struct ComponentRef {
    pub type_id: TypeId,
    pub name: &'static str,
    pub target: Option<ReadTargets>,
}

impl ComponentRef {
    #[must_use]
    pub fn of<C: Component>() -> Self {
        Self {
            type_id: TypeId::of::<C>(),
            name: std::any::type_name::<C>(),
            target: None,
        }
    }

    #[must_use]
    pub fn relation<C: EntityComponent>() -> Self {
        Self {
            type_id: TypeId::of::<C>(),
            name: std::any::type_name::<C>(),
            target: Some(|entity| entity.get::<C>().map(C::targets)),
        }
    }

    #[must_use]
    pub fn datalog_symbol(self) -> Option<&'static str> {
        [
            (
                TypeId::of::<cards::Creature>(),
                datalog::constants::CREATURE,
            ),
            (
                TypeId::of::<cards::OnBattlefield>(),
                datalog::constants::ON_BATTLEFIELD,
            ),
            (TypeId::of::<cards::Tapped>(), datalog::constants::TAPPED),
            (
                TypeId::of::<cards::SummoningSick>(),
                datalog::constants::SUMMONING_SICK,
            ),
            (TypeId::of::<cards::Token>(), datalog::constants::TOKEN),
            (
                TypeId::of::<cards::Attacking>(),
                datalog::constants::ATTACKING,
            ),
        ]
        .into_iter()
        .find(|(type_id, _)| *type_id == self.type_id)
        .map(|(_, symbol)| symbol)
    }
}

#[rustfmt::skip]
impl PartialEq for ComponentRef {
    fn eq(&self, other: &Self) -> bool { self.type_id == other.type_id }
}

impl Eq for ComponentRef {}

#[rustfmt::skip]
impl std::hash::Hash for ComponentRef {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { self.type_id.hash(state); }
}

#[rustfmt::skip]
impl std::fmt::Debug for ComponentRef {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(formatter, "{}", self.name) }
}

#[cfg(test)]
mod tests {
    use crate::cards;

    use super::ComponentRef;

    #[test]
    fn test_usage() {
        let tapped = ComponentRef::of::<cards::Tapped>();
        assert_eq!(tapped, ComponentRef::of::<cards::Tapped>());
        assert_ne!(tapped, ComponentRef::of::<cards::Creature>());
        assert!(tapped.target.is_none());
        let owner = ComponentRef::relation::<cards::Owner>();
        assert!(owner.target.is_some());
        assert_eq!(format!("{tapped:?}"), tapped.name);
        assert_eq!(
            ComponentRef::of::<cards::Creature>().datalog_symbol(),
            Some("creature")
        );
        assert_eq!(
            ComponentRef::of::<cards::OnBattlefield>().datalog_symbol(),
            Some("on_battlefield")
        );
        assert_eq!(
            ComponentRef::of::<cards::Tapped>().datalog_symbol(),
            Some("tapped")
        );
        assert_eq!(
            ComponentRef::of::<cards::SummoningSick>().datalog_symbol(),
            Some("summoning_sick")
        );
        assert_eq!(
            ComponentRef::of::<cards::Token>().datalog_symbol(),
            Some("token")
        );
        assert_eq!(
            ComponentRef::of::<cards::Attacking>().datalog_symbol(),
            Some("attacking")
        );
        assert_eq!(ComponentRef::of::<cards::Owner>().datalog_symbol(), None);
    }
}
