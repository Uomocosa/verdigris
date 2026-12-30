use crate::logic::entity_component::EntityComponent;
use crate::terms;
use bevy::prelude::Component;

/// A component a condition can ask about, named by its `ComponentId`.
///
/// Like `Event::ID`: each component states its id next to its own
/// definition, so `has::<Tapped>()` builds a `ComponentRef` from
/// `Tapped::ID` alone. A relation (`EntityComponent`) carries its id on
/// that trait instead and gets this trait by the blanket impl below.
pub trait ComponentIdentity: Component {
    /// The component's fixed id, e.g. `ComponentId("tapped")`.
    const ID: terms::ComponentId;
}

impl<C: EntityComponent> ComponentIdentity for C {
    const ID: terms::ComponentId = C::ID;
}

#[cfg(test)]
mod tests {
    use crate::logic::ComponentIdentity;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(
            <terms::Tapped as ComponentIdentity>::ID,
            terms::ComponentId("tapped")
        );
        assert_eq!(
            <terms::Owner as ComponentIdentity>::ID,
            terms::ComponentId("owner")
        );
    }
}
