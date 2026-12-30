use magic_vocabulary::logic::entity_component::EntityComponent;

use crate::rules;

pub const fn relation<C: EntityComponent>() -> rules::ComponentTableEntry {
    rules::ComponentTableEntry {
        id: magic_vocabulary::logic::ComponentRef::relation::<C>().id,
        has: rules::ComponentTable::has_of::<C>,
        targets: Some(rules::ComponentTable::targets_of::<C>),
    }
}

// no test_usage necessary
