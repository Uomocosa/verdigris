use bevy::prelude::{Component, Entity};

pub trait EntityComponent: Component {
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
