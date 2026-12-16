use std::collections::HashSet;

use bevy::prelude::Entity;
use vocabulary::logic::event::Event;

use crate::legality;
use crate::rules;

pub fn for_event<E: Event>(holders: &legality::Holders) -> HashSet<Entity> {
    let event_target = rules::Target::event::<E>();
    let mut found = HashSet::new();
    let mut event_restriction_ids: Vec<rules::RestrictionId> = Vec::new();
    for (entity, target, restriction_id) in &holders.restricts {
        if target.covers(&event_target) {
            found.insert(*entity);
            event_restriction_ids.push(*restriction_id);
        }
    }
    for restriction in legality::DatalogLegality::restrictions_for::<E>() {
        let restriction_target = rules::Target::Restriction(restriction.id);
        for (entity, target) in &holders.allows {
            if target.covers(&restriction_target) {
                found.insert(*entity);
            }
        }
    }
    for restriction_id in event_restriction_ids {
        let restriction_target = rules::Target::Restriction(restriction_id);
        for (entity, target) in &holders.allows {
            if target.covers(&restriction_target) {
                found.insert(*entity);
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::legality::Holders;

    use super::for_event;

    #[test]
    fn test_usage() {
        let holders = Holders::default();
        let found = for_event::<events::Play>(&holders);
        assert!(found.is_empty());
    }
}
