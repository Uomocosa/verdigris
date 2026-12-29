use atomic_delegate_macros::atomic_delegates;

use crate::events;
use crate::logic;
use crate::terms;

#[must_use]
pub const fn as_it_becomes_day() -> AsItBecomes {
    AsItBecomes {
        target: terms::Target::event::<events::BecomesDay>(),
        when: logic::Condition::True,
        cause: terms::EventId(""),
    }
}

#[must_use]
pub const fn as_it_becomes_night() -> AsItBecomes {
    AsItBecomes {
        target: terms::Target::event::<events::BecomesNight>(),
        when: logic::Condition::True,
        cause: terms::EventId(""),
    }
}

pub struct AsItBecomes {
    pub(crate) target: terms::Target,
    pub(crate) when: logic::Condition,
    pub(crate) cause: terms::EventId,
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
}

#[atomic_delegates]
impl AsItBecomes {
    #[must_use]
    pub fn do_(self, effect: impl Into<logic::Effect>) -> terms::Modification {}
}
