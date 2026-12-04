use derive_more::Deref;

use crate::events;
use crate::logic;
use crate::terms;

/// A damage event whose source is the subject of a rule hook.
#[derive(Debug, Clone, Deref, PartialEq, Eq, Hash)]
pub struct DamageHook(pub(crate) logic::Condition);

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
    /// Narrow the hooked damage to the definition asked of its source.
    #[must_use]
    pub fn provided(self, definition: impl Into<logic::Definition>) -> Self {
        let definition: logic::Definition = definition.into();
        Self(logic::Condition::from(definition).of(events::DealDamage::SOURCE))
    }

    /// Add an event that happens alongside the hooked damage event.
    #[must_use]
    pub fn also(self, then: logic::Effect) -> terms::Modification {
        let Self(when) = self;
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::DealDamage>(),
            change: terms::Change::Hook {
                holder: events::DealDamage::SOURCE.into(),
                when,
                then: terms::Then::Effects(vec![then]),
            },
        })
    }
}

impl InsteadOf {
    /// Put an event in place of the named result.
    #[must_use]
    pub fn puts(self, then: logic::Effect) -> terms::Modification {
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Result(self.result),
            change: terms::Change::Instead {
                holder: events::DealDamage::SOURCE.into(),
                when: logic::Condition::True,
                then: terms::Then::Effects(vec![then]),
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
    use crate::DEALS_COMBAT_DAMAGE;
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
                    then: terms::Then::Effects(vec![
                        card_text::gain_life(card_text::damage_amount(),)
                            .affected_by(card_text::its_controller())
                    ]),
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
                    then: terms::Then::Effects(vec![
                        card_text::put_counters(MINUS_ONE_MINUS_ONE, card_text::damage_amount(),)
                            .object_from(card_text::recipient())
                    ]),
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
                    then: terms::Then::Effects(vec![
                        card_text::put_counters(POISON, card_text::damage_amount(),)
                            .object_from(card_text::recipient())
                    ]),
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
                    then: terms::Then::Effects(vec![
                        card_text::put_counters(MINUS_ONE_MINUS_ONE, card_text::damage_amount(),)
                            .object_from(card_text::recipient())
                    ]),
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

    #[test]
    fn narrowed_hook_asks_the_definition_of_the_damage_source() {
        let narrowed = THIS
            .whenever(
                card_text::deals_damage()
                    .provided(DEALS_COMBAT_DAMAGE & card_text::player().of(card_text::recipient())),
            )
            .also(card_text::gain_life(1));
        let terms::Modification::Rule(change) = narrowed else {
            panic!("a damage hook is a rule change");
        };
        let terms::Change::Hook { when, .. } = change.change else {
            panic!("a damage hook is a Hook change");
        };
        assert_eq!(
            when,
            logic::Condition::from(
                DEALS_COMBAT_DAMAGE & card_text::player().of(card_text::recipient())
            )
            .of(events::DealDamage::SOURCE)
        );
    }
}
