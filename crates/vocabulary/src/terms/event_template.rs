use crate::terms::{Amount, ArgRef, CounterId};

/// A game event described by its subject and amount.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventTemplate {
    WinGame {
        who: ArgRef,
    },
    LoseGame {
        who: ArgRef,
    },
    Draw {
        who: ArgRef,
        amount: Amount,
    },
    LoseLife {
        who: ArgRef,
        amount: Amount,
    },
    Discard {
        who: ArgRef,
        amount: Amount,
    },
    GainLife {
        who: ArgRef,
        amount: Amount,
    },
    Mill {
        who: ArgRef,
        amount: Amount,
    },
    PutCounters {
        who: ArgRef,
        kind: CounterId,
        amount: Amount,
    },
    Exile {
        what: ArgRef,
    },
    RegenerationApplied {
        what: ArgRef,
    },
    BeginTheGameOnTheBattlefield,
}
