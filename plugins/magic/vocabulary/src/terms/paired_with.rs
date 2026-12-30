use bevy::prelude::{Component, Entity};

use crate::logic::entity_component::EntityComponent;
use crate::terms;

/// 702.95b
///
/// A creature becomes “paired” with another as the result of a soulbond ability.
/// Abilities may refer to a paired creature, the creature another creature is paired with, or
/// whether a creature is paired. An “unpaired” creature is one that is not paired.
///
/// # Notes
///
/// Each of the pair knows the other (`partner`) and the player who controlled the soulbond
/// ability that made the pair (`by`): 702.95e ends the pair when another player gains control
/// of either creature, which cannot be seen from the two creatures alone if both change
/// controller together. This one component is the pair state; there is no second marker.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairedWith {
    pub partner: Entity,
    pub by: terms::PlayerId,
}

#[rustfmt::skip]
impl EntityComponent for PairedWith {
    const ID: terms::ComponentId = terms::ComponentId("paired_with");
    fn targets(&self) -> Vec<Entity> {
        vec![self.partner]
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::terms::PlayerId;

    use super::PairedWith;

    #[test]
    fn test_usage() {
        let bears = Entity::from_raw_u32(1).unwrap();
        let wolfir = Entity::from_raw_u32(2).unwrap();
        let player = Entity::from_raw_u32(3).unwrap();
        let paired = PairedWith {
            partner: bears,
            by: PlayerId(player),
        };
        assert_eq!(paired.partner, bears);
        assert_eq!(paired.by, PlayerId(player));
        assert_eq!(super::EntityComponent::targets(&paired), vec![bears]);
        let _ = wolfir;
    }
}
