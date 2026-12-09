use crate::logic;
use crate::terms::{Amount, ArgRef, EnteringModification, Restriction, Then};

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
    /// 615.1a/615.6/702.64a. A prevention effect: reduce the damage the event would deal.
    /// It is applied in the 616.1 loop alongside replacements, and 616.1f repeats it.
    Prevent {
        holder: ArgRef,
        when: logic::Condition,
        amount: Amount,
    },
    Hook {
        holder: ArgRef,
        when: logic::Condition,
        then: Then,
    },
}
