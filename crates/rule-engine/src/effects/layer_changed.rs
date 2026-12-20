use std::collections::HashMap;

use bevy::prelude::{Entity, Resource};

use crate::cards;

#[derive(Resource, Debug, Default)]
pub struct LayerChanged {
    changed: bool,
    previous: HashMap<Entity, cards::Characteristics>,
}

impl LayerChanged {
    pub fn record(&mut self, entity: Entity, characteristics: &cards::Characteristics) -> bool {
        let changed = self.previous.get(&entity) != Some(characteristics);
        if changed {
            self.changed = true;
            self.previous.insert(entity, characteristics.clone());
        }
        changed
    }
}

#[rustfmt::skip]
impl LayerChanged {
    pub fn take(&mut self) -> bool { std::mem::take(&mut self.changed) }
}

#[cfg(test)]
mod tests {
    use crate::cards::Characteristics;
    use crate::testing;

    use super::LayerChanged;

    #[test]
    fn test_usage() {
        let bears = (testing::GRIZZLY_BEARS.definition)();
        let characteristics = Characteristics::from_printed(&bears, true);
        let mut layer_changed = LayerChanged::default();
        let entity = bevy::prelude::Entity::from_bits(1);
        assert!(layer_changed.record(entity, &characteristics));
        assert!(!layer_changed.record(entity, &characteristics));
        assert!(layer_changed.take());
        assert!(!layer_changed.take());
        assert!(!layer_changed.record(entity, &characteristics));
    }
}
