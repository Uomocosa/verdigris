use crate::events;
use crate::logic;
use crate::terms;

#[must_use]
pub const fn as_it_becomes(designation: terms::DayNight) -> AsItBecomes {
    AsItBecomes {
        designation,
        when: logic::Condition::True,
        cause: terms::EventId(""),
    }
}

pub struct AsItBecomes {
    designation: terms::DayNight,
    when: logic::Condition,
    cause: terms::EventId,
}

impl AsItBecomes {
    #[must_use]
    pub fn if_(mut self, when: impl Into<logic::Condition>) -> Self {
        self.when = when.into();
        self
    }

    #[must_use]
    pub const fn due_to(mut self, cause: terms::EventId) -> Self {
        self.cause = cause;
        self
    }

    #[must_use]
    pub fn do_(self, effect: impl Into<logic::Effect>) -> terms::Modification {
        let (target, when) = match self.designation {
            terms::DayNight::Night => (terms::Target::event::<events::BecomesNight>(), self.when),
            terms::DayNight::Day => (terms::Target::event::<events::BecomesDay>(), self.when),
            terms::DayNight::Neither => (
                terms::Target::event::<events::BecomesDay>(),
                self.when & !logic::Condition::True,
            ),
        };
        terms::Modification::Rule(terms::RuleChange {
            target,
            change: terms::Change::Hook {
                holder: terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY),
                when,
                then: terms::Then::Effects(vec![effect.into()]),
                cause: self.cause,
            },
        })
    }
}
