use crate::logic::entity_component::EntityComponent;
use std::any::TypeId;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{Component, Entity, EntityRef};

type ReadTargets = for<'a> fn(&'a EntityRef<'a>) -> Option<Vec<Entity>>;

/// A reference to an ECS component used by a condition.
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

#[atomic_delegates]
impl ComponentRef {
    #[must_use]
    pub fn datalog_symbol(self) -> Option<&'static str> {}
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::ComponentRef;

    #[test]
    fn test_usage() {
        let tapped = ComponentRef::of::<terms::Tapped>();
        assert_eq!(tapped, ComponentRef::of::<terms::Tapped>());
        assert_ne!(tapped, ComponentRef::of::<terms::Creature>());
        assert!(tapped.target.is_none());
        let owner = ComponentRef::relation::<terms::Owner>();
        assert!(owner.target.is_some());
        assert_eq!(format!("{tapped:?}"), tapped.name);
        assert_eq!(
            ComponentRef::of::<terms::Creature>().datalog_symbol(),
            Some("creature")
        );
        assert_eq!(
            ComponentRef::of::<terms::OnBattlefield>().datalog_symbol(),
            Some("on_battlefield")
        );
        assert_eq!(
            ComponentRef::of::<terms::Tapped>().datalog_symbol(),
            Some("tapped")
        );
        assert_eq!(
            ComponentRef::of::<terms::SummoningSick>().datalog_symbol(),
            Some("summoning_sick")
        );
        assert_eq!(
            ComponentRef::of::<terms::Token>().datalog_symbol(),
            Some("token")
        );
        assert_eq!(
            ComponentRef::of::<terms::Attacking>().datalog_symbol(),
            Some("attacking")
        );
        assert_eq!(ComponentRef::of::<terms::Owner>().datalog_symbol(), None);
    }
}
