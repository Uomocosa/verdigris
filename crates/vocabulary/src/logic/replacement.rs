use derive_more::Deref;

use crate::DEAL_DAMAGE;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

/// A damage event whose source is the subject of a rule hook.
#[derive(Debug, Clone, Deref, PartialEq, Eq, Hash)]
pub struct DamageHook(pub(crate) logic::Condition);

/// The arguments of a damage event as the closure of a damage hook reads them: the event's own
/// arguments, not a triggered ability's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct DamageRoles;

/// Damage that a replacement prevents (615.1): an amount, from sources that the filter names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreventDamage {
    amount: terms::Amount,
    source: logic::Filter,
}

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
                cause: terms::EventId(""),
            },
        })
    }
}

impl DamageRoles {
    /// The source of the damage event.
    #[must_use]
    pub fn source(self) -> terms::ArgRef {
        events::DealDamage::SOURCE.into()
    }

    /// The amount of damage dealt.
    #[must_use]
    pub const fn amount(self) -> terms::Amount {
        card_text::damage_amount()
    }

    /// The recipient of the damage dealt.
    #[must_use]
    pub fn recipient(self) -> terms::ArgRef {
        card_text::recipient().into()
    }
}

impl PreventDamage {
    /// Start a prevention of the given amount of damage, from any source.
    #[must_use]
    pub fn new(amount: impl Into<terms::Amount>) -> Self {
        Self {
            amount: amount.into(),
            source: card_text::any_source(),
        }
    }

    /// Only damage from sources that the filter names is prevented.
    #[must_use]
    pub fn from(mut self, source: impl Into<logic::Filter>) -> Self {
        self.source = source.into();
        self
    }

    /// The prevention held by `who` ("prevent ... to it"): it is the replacement effect
    /// "if [source] would deal damage to [who], prevent that damage" (615.1, 614.1a).
    #[must_use]
    pub fn to(self, who: impl Into<terms::Subject>) -> terms::Continuous {
        card_text::if_(card_text::any_source())
            .would(DEAL_DAMAGE & self.source.of(events::DealDamage::SOURCE))
            .to(who)
            .prevent(self.amount)
    }
}

impl terms::ThisProvided<events::DealDamage> {
    /// Add an event that happens alongside the damage, as part of the damage event itself
    /// (120.3f), not as a triggered ability. The damage's source is the subject; a damage
    /// definition that names it is the hook's condition. A damage trigger is always built by
    /// `provided`, so its trigger event is always `Provided`. Offered on `THIS` only: any
    /// other subject's `provided(..)` has no `also(..)`, instead of silently reading as `THIS`
    /// and losing its filter. An intervening `if_` narrows the hook the same way.
    #[must_use]
    pub fn also(self, then: impl FnOnce(DamageRoles) -> logic::Effect) -> terms::Modification {
        let Self(trigger) = self;
        let definition = match trigger.trigger.event {
            terms::TriggerEvent::Provided { definition, .. } => definition,
            _ => !logic::Condition::True,
        };
        let hook = DamageHook(logic::Condition::True)
            .provided(logic::Definition::<logic::NoRoles>::from(definition));
        let hook = match trigger.trigger.intervening_if {
            Some(condition) => {
                let DamageHook(when) = hook;
                DamageHook(when & condition)
            }
            None => hook,
        };
        hook.also(then(DamageRoles))
    }
}

impl InsteadOf {
    /// Put an event in place of the named result, written from the damage’s own roles
    /// (`|damage| ..`, as lifelink’s hook writes it).
    #[must_use]
    pub fn put<F: FnOnce(DamageRoles) -> logic::Effect>(self, then: F) -> terms::Modification {
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Result(self.result),
            change: terms::Change::Instead {
                holder: events::DealDamage::SOURCE.into(),
                when: logic::Condition::True,
                then: terms::Then::Effects(vec![then(DamageRoles)]),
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
impl<E: logic::Event> From<logic::CantRestriction<E>> for EventVerb {
    fn from(verb: logic::CantRestriction<E>) -> Self { Self { event: verb.event } }
}

#[cfg(test)]
mod tests {
    use crate::DAMAGE_MARKED;
    use crate::DEAL_COMBAT_DAMAGE;
    use crate::DEAL_DAMAGE;
    use crate::LOSES_LIFE;
    use crate::MINUS_ONE_MINUS_ONE;
    use crate::PLAYER;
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
            .provided(DEAL_DAMAGE)
            .also(|damage| damage.source().controller().gain_life(damage.amount()));
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DealDamage>(),
                change: terms::Change::Hook {
                    holder: events::DealDamage::SOURCE.into(),
                    when: logic::Condition::from(DEAL_DAMAGE).of(events::DealDamage::SOURCE),
                    then: terms::Then::Effects(vec![
                        card_text::gain_life(card_text::damage_amount(),)
                            .affected_by(card_text::its_controller())
                    ]),
                    cause: terms::EventId(""),
                },
            })
        );

        let built = THIS.instead_of(DAMAGE_MARKED).put(|damage| {
            card_text::put_counters(damage.amount() * MINUS_ONE_MINUS_ONE).on(damage.recipient())
        });
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Result(DAMAGE_MARKED),
                change: terms::Change::Instead {
                    holder: events::DealDamage::SOURCE.into(),
                    when: logic::Condition::True,
                    then: terms::Then::Effects(vec![
                        card_text::put_counters(card_text::damage_amount() * MINUS_ONE_MINUS_ONE)
                            .on(card_text::recipient())
                    ]),
                },
            })
        );

        let built = THIS
            .instead_of(LOSES_LIFE)
            .put(|damage| card_text::put_counters(damage.amount() * POISON).on(damage.recipient()));
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Result(LOSES_LIFE),
                change: terms::Change::Instead {
                    holder: events::DealDamage::SOURCE.into(),
                    when: logic::Condition::True,
                    then: terms::Then::Effects(vec![
                        card_text::put_counters(card_text::damage_amount() * POISON)
                            .on(card_text::recipient())
                    ]),
                },
            })
        );

        let built = THIS.instead_of(DAMAGE_MARKED).put(|damage| {
            card_text::put_counters(damage.amount() * MINUS_ONE_MINUS_ONE).on(damage.recipient())
        });
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Result(DAMAGE_MARKED),
                change: terms::Change::Instead {
                    holder: events::DealDamage::SOURCE.into(),
                    when: logic::Condition::True,
                    then: terms::Then::Effects(vec![
                        card_text::put_counters(card_text::damage_amount() * MINUS_ONE_MINUS_ONE)
                            .on(card_text::recipient())
                    ]),
                },
            })
        );

        let built = THIS.doesnt(card_text::TAP).when_caused_by(card_text::attack());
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
            .provided(DEAL_COMBAT_DAMAGE & logic::Filter::from(PLAYER).of(card_text::recipient()))
            .also(|_| card_text::gain_life(1));
        let terms::Modification::Rule(change) = narrowed else {
            panic!("a damage hook is a rule change");
        };
        let terms::Change::Hook { when, .. } = change.change else {
            panic!("a damage hook is a Hook change");
        };
        assert_eq!(
            when,
            logic::Condition::from(
                DEAL_COMBAT_DAMAGE & logic::Filter::from(PLAYER).of(card_text::recipient())
            )
            .of(events::DealDamage::SOURCE)
        );
    }
}
