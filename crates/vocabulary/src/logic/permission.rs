use crate::events;
use crate::logic;
use crate::terms;

/// A restriction that is being ignored until a verb says who ignores it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IgnoresRestriction {
    pub(crate) restriction: logic::RestrictionId,
}

/// A definition that a value counts as until a condition says when.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CountsAsDefinition {
    pub(crate) definition: logic::Definition,
}

/// An event that may happen despite a restriction that would forbid it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MayPermission {
    pub(crate) holder: terms::ArgId,
    pub(crate) other: terms::ArgId,
    pub(crate) restriction: logic::RestrictionId,
}

/// A permission that has named the target it may reach, awaiting the condition that permits it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MayTo {
    pub(crate) holder: terms::ArgId,
    pub(crate) other: terms::ArgId,
    pub(crate) restriction: logic::RestrictionId,
    pub(crate) target: logic::Condition,
}

/// The amount of combat damage being assigned, before a comparison is named.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AssignedDamageAmount;

#[rustfmt::skip]
impl IgnoresRestriction {
    /// Ignore the restriction if the verb's subject takes the event, as `when` writes it.
    #[must_use]
    pub fn if_<E: logic::Event>(self, verb: &logic::CantRestriction<E>) -> terms::Modification { self.when(verb) }
}

impl IgnoresRestriction {
    /// Ignore the restriction when the verb's subject takes the event.
    #[must_use]
    pub fn when<E: logic::Event>(self, verb: &logic::CantRestriction<E>) -> terms::Modification {
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(self.restriction),
            change: terms::Change::AsThough {
                holder: verb.subject.into(),
            },
        })
    }
}

#[rustfmt::skip]
impl CountsAsDefinition {
    /// Count as the definition if the condition holds, as `when` writes it.
    #[must_use]
    pub fn if_(self, when: impl Into<logic::Condition>) -> terms::Modification { self.when(when.into()) }
}

impl CountsAsDefinition {
    /// Count as the definition when the condition holds.
    #[must_use]
    pub fn when(self, when: logic::Condition) -> terms::Modification {
        self.definition.widened(when)
    }
}

impl MayPermission {
    /// Permit the event when its target is the named player or permanent, once a condition holds.
    ///
    /// The restriction id comes from the verb: `card_text::assign_combat_damage()` cites 510.1c.
    #[must_use]
    pub const fn to(self, target: logic::Condition) -> MayTo {
        MayTo {
            holder: self.holder,
            other: self.other,
            restriction: self.restriction,
            target,
        }
    }
}

impl MayTo {
    /// Permit the event only once every object matching the filter satisfies the definition.
    #[must_use]
    pub fn once(self, when: impl Into<logic::Condition>) -> terms::Modification {
        let when = when.into();
        let target = self.target.substitute_this(self.holder).of(self.other);
        let once = when.substitute_this(self.holder);
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(self.restriction),
            change: terms::Change::Allow {
                holder: self.holder.into(),
                when: target & once,
            },
        })
    }
}

#[rustfmt::skip]
impl AssignedDamageAmount {
    #[must_use]
    pub const fn greater_than(self, threshold: i32) -> logic::Condition {
        events::AssignCombatDamage::AMOUNT
            .is_amount(logic::Comparison::GreaterThan(threshold))
    }
}

#[cfg(test)]
mod tests {
    use crate::FIRST_STRIKE_DAMAGE_STEP;
    use crate::LETHAL_DAMAGE;
    use crate::REGULAR_DAMAGE_STEP;
    use crate::THIS;
    use crate::card_text;
    use crate::events;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::AssignedDamageAmount;
    use super::CountsAsDefinition;
    use super::IgnoresRestriction;
    use super::MayPermission;

    #[test]
    fn test_usage() {
        let built = THIS.ignores(events::attack::SUMMONING_SICK).when(&card_text::attack());
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::attack::SUMMONING_SICK),
                change: terms::Change::AsThough {
                    holder: events::Attack::ATTACKER.into(),
                },
            })
        );

        let built = THIS.ignores(keywords::flying::BLOCKERS).when(&card_text::block());
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(keywords::flying::BLOCKERS),
                change: terms::Change::AsThough {
                    holder: events::DeclareBlocker::BLOCKER.into(),
                },
            })
        );

        let built = THIS.ignores(events::cast::SORCERY_TIMING).when(&card_text::casting());
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::cast::SORCERY_TIMING),
                change: terms::Change::AsThough {
                    holder: events::Cast::SPELL.into(),
                },
            })
        );

        let built = THIS
            .may(&card_text::assign_combat_damage())
            .to(card_text::attacked_by(THIS))
            .once(card_text::each(card_text::creature_blocking(THIS)).is_assigned(LETHAL_DAMAGE));
        let target = logic::Condition::Of(
            events::AssignCombatDamage::TARGET.into(),
            Box::new(logic::Condition::Is(terms::ArgRef::DefendingPlayerOf(
                events::AssignCombatDamage::SOURCE,
            ))),
        );
        let once = logic::Condition::EachAssigned(
            Box::new(card_text::creature_blocking(
                events::AssignCombatDamage::SOURCE,
            )),
            LETHAL_DAMAGE.into(),
        );
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::assign_combat_damage::NOT_A_BLOCKER),
                change: terms::Change::Allow {
                    holder: events::AssignCombatDamage::SOURCE.into(),
                    when: target & once,
                },
            })
        );

        let built = THIS
            .counts_as(LETHAL_DAMAGE)
            .when(card_text::assigning_combat_damage().greater_than(0));
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Definition(terms::DefinitionId("glossary/lethal-damage")),
                change: terms::Change::Allow {
                    holder: events::AssignCombatDamage::SOURCE.into(),
                    when: events::AssignCombatDamage::AMOUNT
                        .is_amount(logic::Comparison::GreaterThan(0)),
                },
            })
        );

        let built = THIS.join(FIRST_STRIKE_DAMAGE_STEP);
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Definition(terms::DefinitionId(
                    "510.4/first-strike-damage-step"
                )),
                change: terms::Change::Allow {
                    holder: events::JoinCombatDamageStep::CREATURE.into(),
                    when: logic::Condition::True,
                },
            })
        );

        let built = THIS.join(REGULAR_DAMAGE_STEP);
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Definition(terms::DefinitionId("510.4/regular-damage-step")),
                change: terms::Change::Allow {
                    holder: events::JoinCombatDamageStep::CREATURE.into(),
                    when: logic::Condition::True,
                },
            })
        );
    }

    #[test]
    fn if_writes_what_when_writes() {
        assert_eq!(
            THIS.ignores(events::attack::SUMMONING_SICK).if_(&card_text::attack()),
            THIS.ignores(events::attack::SUMMONING_SICK).when(&card_text::attack())
        );
        assert_eq!(
            THIS.counts_as(LETHAL_DAMAGE).if_(card_text::assigning_combat_damage().greater_than(0)),
            THIS.counts_as(LETHAL_DAMAGE)
                .when(card_text::assigning_combat_damage().greater_than(0))
        );
    }

    #[test]
    fn builders_start_from_the_event_roles() {
        let ignored = IgnoresRestriction {
            restriction: events::attack::SUMMONING_SICK,
        }
        .when(&card_text::attack());
        assert_eq!(
            ignored,
            THIS.ignores(events::attack::SUMMONING_SICK).when(&card_text::attack())
        );

        let counted = CountsAsDefinition {
            definition: LETHAL_DAMAGE.into(),
        }
        .when(AssignedDamageAmount.greater_than(0));
        assert_eq!(
            counted,
            THIS.counts_as(LETHAL_DAMAGE)
                .when(card_text::assigning_combat_damage().greater_than(0))
        );

        let may = MayPermission {
            holder: events::AssignCombatDamage::SOURCE,
            other: events::AssignCombatDamage::TARGET,
            restriction: events::assign_combat_damage::NOT_A_BLOCKER,
        };
        let to = may.to(card_text::attacked_by(THIS));
        assert_eq!(to.holder, events::AssignCombatDamage::SOURCE);
        assert_eq!(to.other, events::AssignCombatDamage::TARGET);
        assert_eq!(to.restriction, events::assign_combat_damage::NOT_A_BLOCKER);
        assert_eq!(
            to.once(card_text::each(card_text::creature_blocking(THIS)).is_assigned(LETHAL_DAMAGE)),
            THIS.may(&card_text::assign_combat_damage()).to(card_text::attacked_by(THIS)).once(
                card_text::each(card_text::creature_blocking(THIS)).is_assigned(LETHAL_DAMAGE)
            )
        );
    }
}
