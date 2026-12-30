use crate::terms;
use bevy::prelude::{Component, Entity};

/// A component that points at the entities its game object refers to.
pub trait EntityComponent: Component {
    /// The component's fixed id, e.g. `ComponentId("controller")` (see `ComponentIdentity`).
    const ID: terms::ComponentId;

    fn targets(&self) -> Vec<Entity>;
}

#[cfg(test)]
mod tests {
    use crate::logic::entity_component::EntityComponent;
    use crate::terms;

    #[test]
    fn test_usage() {
        let owner = terms::Owner(terms::PlayerId(bevy::prelude::Entity::PLACEHOLDER));
        assert_eq!(owner.targets(), vec![bevy::prelude::Entity::PLACEHOLDER]);
    }
}
