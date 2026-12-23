use crate::BATTLEFIELD;
use crate::card_text;
use crate::creature;
use crate::events;
use crate::logic;
use crate::terms;

#[must_use]
pub fn all(filter: impl Into<logic::Filter>) -> terms::All {
    terms::All(filter.into())
}

#[must_use]
pub fn you() -> terms::All {
    card_text::all(logic::Filter::player() & logic::Filter::controlled_by(logic::Players::You))
}

#[must_use]
pub fn each_opponent() -> terms::All {
    card_text::all(
        logic::Filter::player() & logic::Filter::controlled_by(logic::Players::Opponents),
    )
}

#[must_use]
pub fn this() -> terms::All {
    card_text::all(creature() & logic::Filter::source())
}

#[must_use]
pub fn enchanted() -> terms::All {
    card_text::all(creature() & logic::Filter::enchanted())
}

#[must_use]
pub fn equipped() -> terms::All {
    card_text::all(creature() & logic::Filter::equipped())
}

#[must_use]
pub fn enter_tapped() -> terms::Replacement {
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<events::MoveToZone>(),
        change: terms::Change::Modify {
            holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
            when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
            modification: terms::EnteringModification::EntersTapped,
        },
    }))
}

#[must_use]
pub fn enters_with_face(face: terms::Face) -> terms::Replacement {
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<events::MoveToZone>(),
        change: terms::Change::Modify {
            holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
            when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
            modification: terms::EnteringModification::EntersFace(face),
        },
    }))
}

#[must_use]
pub fn enters_with(amount: terms::CounterAmount) -> terms::Replacement {
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<events::MoveToZone>(),
        change: terms::Change::Modify {
            holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
            when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
            modification: terms::EnteringModification::EntersWithCounters(amount),
        },
    }))
}

#[must_use]
pub fn enters_with_read_ahead() -> terms::Replacement {
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<events::MoveToZone>(),
        change: terms::Change::Modify {
            holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
            when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
            modification: terms::EnteringModification::ReadAhead,
        },
    }))
}

#[must_use]
pub fn as_turned_face_up(amount: terms::CounterAmount) -> terms::Replacement {
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<events::TurnFaceUp>(),
        change: terms::Change::Modify {
            holder: terms::ArgRef::Arg(events::TurnFaceUp::PERMANENT),
            when: logic::Condition::True,
            modification: terms::EnteringModification::EntersWithCounters(amount),
        },
    }))
}

#[must_use]
pub fn devouring(
    per: terms::KeywordAmount,
    quality: impl Into<logic::Filter>,
) -> terms::Replacement {
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<events::MoveToZone>(),
        change: terms::Change::Modify {
            holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
            when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
            modification: terms::EnteringModification::Devour {
                per,
                quality: Box::new(quality.into()),
            },
        },
    }))
}

#[must_use]
pub fn amplifying(per: terms::KeywordAmount) -> terms::Replacement {
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<events::MoveToZone>(),
        change: terms::Change::Modify {
            holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
            when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
            modification: terms::EnteringModification::Amplify { per },
        },
    }))
}

#[must_use]
pub fn tributing(amount: terms::KeywordAmount) -> terms::Replacement {
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<events::MoveToZone>(),
        change: terms::Change::Modify {
            holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
            when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
            modification: terms::EnteringModification::Tribute { amount },
        },
    }))
}

#[must_use]
pub fn sunburst_entering() -> terms::Replacement {
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<events::MoveToZone>(),
        change: terms::Change::Modify {
            holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
            when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
            modification: terms::EnteringModification::Sunburst,
        },
    }))
}

#[must_use]
pub fn ravenous_entering() -> terms::Replacement {
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<events::MoveToZone>(),
        change: terms::Change::Modify {
            holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
            when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
            modification: terms::EnteringModification::Ravenous,
        },
    }))
}

#[must_use]
pub fn compleated_entering() -> terms::Replacement {
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<events::MoveToZone>(),
        change: terms::Change::Modify {
            holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
            when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
            modification: terms::EnteringModification::Compleated,
        },
    }))
}

#[must_use]
pub fn if_(filter: impl Into<logic::Filter>) -> terms::If {
    terms::If(all(filter))
}

#[must_use]
pub fn if_a(filter: impl Into<logic::Filter>) -> terms::If {
    if_(filter)
}

#[must_use]
pub fn if_you() -> terms::If {
    terms::If(you())
}

#[must_use]
pub fn if_a_player() -> terms::If {
    terms::If(all(logic::Filter::player()))
}

#[must_use]
pub fn if_an_opponent() -> terms::If {
    terms::If(each_opponent())
}
