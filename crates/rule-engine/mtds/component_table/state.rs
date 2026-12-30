use magic_vocabulary::logic;

use crate::rules;

pub const fn state<C: logic::ComponentIdentity>() -> rules::ComponentTableEntry {
    rules::ComponentTableEntry {
        id: logic::ComponentRef::of::<C>().id,
        has: rules::ComponentTable::has_of::<C>,
        targets: None,
    }
}

// no test_usage necessary
