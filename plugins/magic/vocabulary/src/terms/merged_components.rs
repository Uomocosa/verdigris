use crate::logic;
use crate::terms;
use bevy::prelude::{Component, Entity};
use derive_more::Deref;

/// 729.2.
///
/// To merge an object with a permanent, place that object on top of or under that permanent.
/// That permanent becomes a merged permanent represented by the card or copy that represented
/// that object in addition to any other components that were representing it.
///
/// # Notes
///
/// The list is the card or copy entities representing the merged permanent, topmost first; the
/// first entity is the topmost component. The permanent itself is the same object it was before
/// (729.2c): its entity carries this list, and every other component entity has no zone of its
/// own while it is part of the merged permanent.
#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct MergedComponents(pub Vec<Entity>);

#[rustfmt::skip]
impl logic::entity_component::EntityComponent for MergedComponents {
    const ID: terms::ComponentId = terms::ComponentId("merged_components");
    fn targets(&self) -> Vec<Entity> { (**self).clone() }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::entity_component::EntityComponent;
    use crate::terms;

    use super::MergedComponents;

    #[test]
    fn test_usage() {
        let top = Entity::PLACEHOLDER;
        let under = Entity::from_bits(2);
        let components = MergedComponents(vec![top, under]);
        assert_eq!(
            *components,
            vec![top, under],
            "729.2: topmost component first"
        );
        assert_eq!(components.targets(), vec![top, under]);
        assert_eq!(
            components,
            terms::MergedComponents(vec![Entity::PLACEHOLDER, Entity::from_bits(2)])
        );
    }
}
