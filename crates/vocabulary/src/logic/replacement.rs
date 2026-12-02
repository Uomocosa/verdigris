use crate::events;
use crate::logic;
use crate::terms;

/// A damage event whose source is the subject of a rule hook.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DamageHook;

/// An event result that another event replaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InsteadOf {
    pub(crate) result: terms::ResultId,
}

/// An event that a rule skips, before the cause is named.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SkipEvent {
    pub(crate) event: terms::EventId,
}

/// The event named by a verb, used as the cause of another event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EventVerb {
    pub(crate) event: terms::EventId,
}

impl DamageHook {
    /// Add an event that happens alongside the hooked damage event.
    #[must_use]
    pub fn also(self, then: terms::EventTemplate) -> terms::Modification {
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::DealDamage>(),
            change: terms::Change::Hook {
                holder: events::DealDamage::SOURCE.into(),
                when: logic::Condition::True,
                then: terms::Then::Events(vec![then]),
            },
        })
    }
}

impl InsteadOf {
    /// Put an event in place of the named result.
    #[must_use]
    pub fn puts(self, then: terms::EventTemplate) -> terms::Modification {
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Result(self.result),
            change: terms::Change::Instead {
                holder: events::DealDamage::SOURCE.into(),
                when: logic::Condition::True,
                then: terms::Then::Events(vec![then]),
            },
        })
    }
}

impl SkipEvent {
    /// Start a skip of the named event.
    #[must_use]
    pub const fn of(verb: EventVerb) -> Self {
        Self { event: verb.event }
    }

    /// Skip the event when it is caused by the named event.
    #[must_use]
    pub fn when_caused_by(self, cause: impl Into<EventVerb>) -> terms::Modification {
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Event(self.event),
            change: terms::Change::Skip {
                when: logic::Condition::CausedBy(cause.into().event),
            },
        })
    }
}

impl EventVerb {
    /// Name the event carried by a verb type.
    #[must_use]
    pub const fn of<E: logic::event::Event>() -> Self {
        Self { event: E::ID }
    }
}

#[rustfmt::skip]
impl From<logic::CantRestriction> for EventVerb {
    fn from(verb: logic::CantRestriction) -> Self { Self { event: verb.event } }
}

#[cfg(test)]
mod tests {
    use crate::DAMAGE_MARKED;
    use crate::LOSES_LIFE;
    use crate::MINUS_ONE_MINUS_ONE;
    use crate::POISON;
    use crate::THIS;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    #[test]
    fn test_usage() {
        let built = THIS
            .whenever(card_text::deals_damage())
            .also(card_text::its_controller().gains_life(card_text::damage_amount()));
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DealDamage>(),
                change: terms::Change::Hook {
                    holder: events::DealDamage::SOURCE.into(),
                    when: logic::Condition::True,
                    then: terms::Then::Events(vec![terms::EventTemplate::GainLife {
                        who: events::DealDamage::SOURCE.controller(),
                        amount: terms::Amount::FromArg(events::DealDamage::AMOUNT),
                    }]),
                },
            })
        );

        let built = THIS.instead_of(DAMAGE_MARKED).puts(
            MINUS_ONE_MINUS_ONE.counters(card_text::damage_amount()).on(card_text::recipient()),
        );
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Result(DAMAGE_MARKED),
                change: terms::Change::Instead {
                    holder: events::DealDamage::SOURCE.into(),
                    when: logic::Condition::True,
                    then: terms::Then::Events(vec![terms::EventTemplate::PutCounters {
                        who: events::DealDamage::RECIPIENT.into(),
                        kind: MINUS_ONE_MINUS_ONE,
                        amount: terms::Amount::FromArg(events::DealDamage::AMOUNT),
                    }]),
                },
            })
        );

        let built = THIS
            .instead_of(LOSES_LIFE)
            .puts(POISON.counters(card_text::damage_amount()).on(card_text::recipient()));
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Result(LOSES_LIFE),
                change: terms::Change::Instead {
                    holder: events::DealDamage::SOURCE.into(),
                    when: logic::Condition::True,
                    then: terms::Then::Events(vec![terms::EventTemplate::PutCounters {
                        who: events::DealDamage::RECIPIENT.into(),
                        kind: POISON,
                        amount: terms::Amount::FromArg(events::DealDamage::AMOUNT),
                    }]),
                },
            })
        );

        let built = THIS.instead_of(DAMAGE_MARKED).puts(
            MINUS_ONE_MINUS_ONE.counters(card_text::damage_amount()).on(card_text::recipient()),
        );
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Result(DAMAGE_MARKED),
                change: terms::Change::Instead {
                    holder: events::DealDamage::SOURCE.into(),
                    when: logic::Condition::True,
                    then: terms::Then::Events(vec![terms::EventTemplate::PutCounters {
                        who: events::DealDamage::RECIPIENT.into(),
                        kind: MINUS_ONE_MINUS_ONE,
                        amount: terms::Amount::FromArg(events::DealDamage::AMOUNT),
                    }]),
                },
            })
        );

        let built = THIS.doesnt(card_text::tap()).when_caused_by(card_text::attack());
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Tap>(),
                change: terms::Change::Skip {
                    when: logic::Condition::CausedBy(events::Attack::ID),
                },
            })
        );
    }
}
