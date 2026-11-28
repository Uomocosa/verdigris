use derive_more::From;

use crate::counters;
use crate::rules;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArgKind {
    Entity,
    Entities,
    Player,
    Amount,
    Event,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Window {
    ThisTurn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Amount {
    Fixed(u32),
    FromArg(rules::ArgId),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Change {
    AsThough {
        holder: rules::ArgRef,
    },
    Allow {
        holder: rules::ArgRef,
        when: rules::Condition,
    },
    Restrict {
        holder: rules::ArgRef,
        restriction: rules::Restriction,
    },
    Must,
    Skip {
        when: rules::Condition,
    },
    Perform {
        when: rules::Condition,
    },
    Set(u32),
    Increase(u32),
    Decrease(u32),
    NoMaximum,
    Instead {
        holder: rules::ArgRef,
        when: rules::Condition,
        then: rules::Then,
    },
    Hook {
        holder: rules::ArgRef,
        when: rules::Condition,
        then: rules::Then,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Legality {
    Legal,
    Illegal(Vec<rules::Why>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Why {
    Restriction(rules::RestrictionId),
    NotMatching,
    NotPerformable,
    NotYours,
    NotAttacking,
    BlocksMoreThanOne,
    Required,
    WrongTiming,
}

#[must_use]
pub const fn may(then: rules::EventTemplate) -> rules::Then {
    rules::Then::May(then)
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, From)]
pub enum Then {
    Events(Vec<rules::EventTemplate>),
    May(rules::EventTemplate),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventTemplate {
    WinGame {
        who: rules::ArgRef,
    },
    LoseGame {
        who: rules::ArgRef,
    },
    Draw {
        who: rules::ArgRef,
        amount: rules::Amount,
    },
    LoseLife {
        who: rules::ArgRef,
        amount: rules::Amount,
    },
    Discard {
        who: rules::ArgRef,
        amount: rules::Amount,
    },
    GainLife {
        who: rules::ArgRef,
        amount: rules::Amount,
    },
    Mill {
        who: rules::ArgRef,
        amount: rules::Amount,
    },
    PutCounters {
        who: rules::ArgRef,
        kind: counters::CounterId,
        amount: rules::Amount,
    },
    Exile {
        what: rules::ArgRef,
    },
    BeginTheGameOnTheBattlefield,
}
