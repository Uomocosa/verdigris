use crate::logic::Condition;
use crate::terms::{ArgRef, Restriction, Then};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Change {
    AsThough {
        holder: ArgRef,
    },
    Allow {
        holder: ArgRef,
        when: Condition,
    },
    Restrict {
        holder: ArgRef,
        restriction: Restriction,
    },
    Must,
    Skip {
        when: Condition,
    },
    Perform {
        when: Condition,
    },
    Set(u32),
    Increase(u32),
    Decrease(u32),
    NoMaximum,
    Instead {
        holder: ArgRef,
        when: Condition,
        then: Then,
    },
    Hook {
        holder: ArgRef,
        when: Condition,
        then: Then,
    },
}
