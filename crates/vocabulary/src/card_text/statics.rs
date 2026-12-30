use crate::BATTLEFIELD;
use crate::OPPONENT;
use crate::PLAYER;
use crate::THIS;
use crate::YOU;
use crate::card_text;
use crate::creature;
use crate::events;
use crate::logic;
use crate::terms;

#[must_use]
pub fn all<G: logic::Grouped>(subjects: G) -> G::Output {
    subjects.grouped()
}

#[must_use]
pub const fn you() -> logic::PlayersGroup {
    logic::PlayersGroup(logic::Players::You)
}

#[must_use]
pub fn this() -> logic::ObjectsGroup {
    card_text::all(creature() & logic::Filter::from(THIS))
}

#[must_use]
pub fn enchanted() -> logic::ObjectsGroup {
    card_text::all(creature() & logic::Condition::Enchanted)
}

#[must_use]
pub fn equipped() -> logic::ObjectsGroup {
    card_text::all(creature() & logic::Condition::Enchanted)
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
pub fn enters_transformed() -> terms::Replacement {
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<events::MoveToZone>(),
        change: terms::Change::Modify {
            holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
            when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
            modification: terms::EnteringModification::EntersFace(terms::Face::Back),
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
pub const fn colors_of_mana_spent() -> terms::Amount {
    terms::Amount::ColorsOfManaSpent
}

#[must_use]
pub const fn chosen_variable(variable: terms::VariableName) -> terms::Amount {
    terms::Amount::ChosenVariable(variable)
}

#[must_use]
pub const fn chosen_variable_is(
    variable: terms::VariableName,
    comparison: logic::Comparison,
) -> logic::Condition {
    logic::Condition::ChosenVariable(variable, comparison)
}

#[must_use]
pub const fn phyrexian_life_paid() -> terms::Amount {
    terms::Amount::PhyrexianLifePaid
}

#[must_use]
pub const fn entering_counters(kind: terms::CounterId) -> terms::Amount {
    terms::Amount::EnteringCounters(kind)
}

#[must_use]
pub fn instead_enters_with(amount: terms::CounterAmount) -> terms::Replacement {
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<events::MoveToZone>(),
        change: terms::Change::Modify {
            holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
            when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
            modification: terms::EnteringModification::InsteadEntersWithCounters(Box::new(amount)),
        },
    }))
}

#[must_use]
pub fn if_(filter: impl Into<logic::Filter>) -> terms::If {
    terms::If(filter.into())
}

#[must_use]
pub fn if_you() -> terms::If {
    terms::If(logic::Filter::from(YOU))
}

#[must_use]
pub fn if_a_player() -> terms::If {
    terms::If(logic::Filter::from(PLAYER))
}

#[must_use]
pub fn if_an_opponent() -> terms::If {
    terms::If(logic::Filter::from(OPPONENT))
}
