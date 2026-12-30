use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;

use crate::rules;

#[derive(Debug, Clone, Default)]
pub struct Holders {
    pub(crate) allows: Vec<(Entity, rules::Target)>,
    pub(crate) restricts: Vec<(Entity, rules::Target, rules::RestrictionId)>,
}

#[atomic_delegates]
impl Holders {
    #[must_use]
    pub(crate) fn for_event<E: magic_vocabulary::logic::event::Event>(
        &self,
    ) -> std::collections::HashSet<Entity> {
    }
}

#[cfg(test)]
mod tests {

    use crate::datalog::Holders;

    #[test]
    fn test_usage() {
        let holders = Holders::default();
        assert_eq!(holders.allows, Vec::new());
        assert_eq!(holders.restricts, Vec::new());
    }
}
