use std::collections::HashSet;

use crate::DAMAGE_MARKED;
use crate::LOSES_LIFE;
use crate::rules;
use vocabulary::logic::value_rule::ValueRule;

pub fn engine() -> rules::RuleRegistry {
    let mut events = HashSet::<rules::EventId>::new();
    let mut restrictions = HashSet::<rules::RestrictionId>::new();
    let mut duplicates = Vec::<rules::EventId>::new();
    let (ids, lists) = rules::RuleRegistry::engine_ids_and_lists();
    for (id, list) in ids.into_iter().zip(lists) {
        duplicates.extend((!events.insert(id)).then_some(id));
        restrictions.extend(list.iter().map(|restriction| restriction.id));
    }
    restrictions.extend(rules::RuleRegistry::keyword_restriction_ids());
    let results = HashSet::from([LOSES_LIFE, DAMAGE_MARKED]);
    let named = vocabulary::DEFINITIONS.iter().filter_map(vocabulary::logic::Definition::named);
    let definitions = named.map(|definition| definition.id).collect();
    let values = HashSet::from([
        rules::LandPlays::ID,
        rules::MaximumHandSize::ID,
        rules::BlocksPerCreature::ID,
        rules::DrawsPerTurn::ID,
    ]);
    rules::RuleRegistry {
        events,
        results,
        restrictions,
        definitions,
        values,
        duplicates,
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::rules;
    use vocabulary::logic::event::Event;
    use vocabulary::logic::value_rule::ValueRule;

    use super::engine;

    #[test]
    fn test_usage() {
        let registry = engine();
        assert!(registry.events.contains(&events::Draw::ID));
        assert!(registry.restrictions.contains(&events::attack::SUMMONING_SICK));
        assert!(registry.restrictions.contains(&events::activate::SUMMONING_SICK));
        assert!(registry.values.contains(&rules::LandPlays::ID));
        assert_eq!(events::Draw::ID, rules::EventId("121.1/draw"));
    }
}
