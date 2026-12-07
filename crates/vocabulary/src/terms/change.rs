use crate::logic;
use crate::terms::{ArgRef, EnteringModification, Restriction, Then};

/// How a rule changes the event it applies to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Change {
    AsThough {
        holder: ArgRef,
    },
    Allow {
        holder: ArgRef,
        when: logic::Condition,
    },
    Restrict {
        holder: ArgRef,
        restriction: Restriction,
    },
    Must,
    Skip {
        when: logic::Condition,
    },
    Perform {
        when: logic::Condition,
    },
    Set(u32),
    Increase(u32),
    Decrease(u32),
    NoMaximum,
    Instead {
        holder: ArgRef,
        when: logic::Condition,
        then: Then,
    },
    /// 614.1c/d/614.12. Keep the event and change how it happens (616.1f).
    Modify {
        holder: ArgRef,
        when: logic::Condition,
        modification: EnteringModification,
    },
    Hook {
        holder: ArgRef,
        when: logic::Condition,
        then: Then,
    },
}
