use crate::datalog;
use crate::logic::component_identity::ComponentIdentity;
use crate::logic::entity_component::EntityComponent;
use crate::terms;

/// A reference to an ECS component used by a condition.
///
/// Plain data: the component's fixed `ComponentId` and nothing else (no
/// `TypeId`, no function), so a condition can be written as bytes. The
/// rule engine turns the id back into a component lookup in its one table.
#[derive(Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct ComponentRef {
    pub id: terms::ComponentId,
}

impl ComponentRef {
    #[must_use]
    pub const fn of<C: ComponentIdentity>() -> Self {
        Self { id: C::ID }
    }

    #[must_use]
    pub const fn relation<C: EntityComponent>() -> Self {
        Self { id: C::ID }
    }
}

#[rustfmt::skip]
impl ComponentRef {
    #[must_use] pub fn datalog_symbol(self) -> Option<&'static str> { datalog::constants::DATALOG_STATES.contains(&self.id).then_some(*self.id) }
}

#[rustfmt::skip]
impl std::fmt::Debug for ComponentRef {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(formatter, "{}", *self.id) }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::logic::ComponentIdentity;
    use crate::terms;

    use super::ComponentRef;

    #[test]
    fn test_usage() {
        let tapped = ComponentRef::of::<terms::Tapped>();
        assert_eq!(tapped, ComponentRef::of::<terms::Tapped>());
        assert_ne!(tapped, ComponentRef::of::<terms::Creature>());
        assert_eq!(tapped.id, terms::ComponentId("tapped"));
        let owner = ComponentRef::relation::<terms::Owner>();
        assert_eq!(owner.id, terms::ComponentId("owner"));
        assert_eq!(format!("{tapped:?}"), "tapped");
        for state in datalog::constants::DATALOG_STATES {
            let component = ComponentRef { id: *state };
            assert_eq!(component.datalog_symbol(), Some(**state));
        }
        assert_eq!(
            ComponentRef::of::<terms::Creature>().datalog_symbol(),
            Some(*terms::Creature::ID)
        );
        assert_eq!(
            ComponentRef::of::<terms::Tapped>().datalog_symbol(),
            Some(*terms::Tapped::ID)
        );
        assert_eq!(
            ComponentRef::of::<terms::Attacking>().datalog_symbol(),
            Some(*terms::Attacking::ID)
        );
        assert_eq!(ComponentRef::of::<terms::Owner>().datalog_symbol(), None);
        assert_eq!(
            ComponentRef::of::<crate::logic::CardDefinition>().datalog_symbol(),
            None
        );
    }
}
