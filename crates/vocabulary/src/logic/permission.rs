use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

use bevy::prelude::Component;

/// A restriction that is being ignored until a verb says who ignores it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IgnoresRestriction {
    pub(crate) restriction: logic::RestrictionId,
}

/// A definition that a value counts as until a condition says when.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CountsAsDefinition {
    pub(crate) definition: terms::DefinitionId,
}

/// An event that may happen despite a restriction that would forbid it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MayPermission {
    pub(crate) holder: terms::ArgId,
    pub(crate) other: terms::ArgId,
}

/// A permission that has named the restriction it may ignore, awaiting a target.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MayPastRestriction {
    pub(crate) holder: terms::ArgId,
    pub(crate) other: terms::ArgId,
    pub(crate) restriction: logic::RestrictionId,
}

/// The amount of combat damage being assigned, before a comparison is named.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AssignedDamageAmount;

impl IgnoresRestriction {
    /// Ignore the restriction when the verb's subject takes the event.
    #[must_use]
    pub fn when(self, verb: &logic::CantRestriction) -> terms::Modification {
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(self.restriction),
            change: terms::Change::AsThough {
                holder: verb.subject.into(),
            },
        })
    }
}

impl CountsAsDefinition {
    /// Count as the definition when the condition holds.
    #[must_use]
    pub fn when(self, when: logic::Condition) -> terms::Modification {
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Definition(self.definition),
            change: terms::Change::Allow {
                holder: events::AssignCombatDamage::SOURCE.into(),
                when,
            },
        })
    }
}

#[rustfmt::skip]
impl MayPermission {
    #[must_use]
    pub const fn past(self, restriction: logic::RestrictionId) -> MayPastRestriction {
        MayPastRestriction { holder: self.holder, other: self.other, restriction }
    }
}

impl MayPastRestriction {
    /// Allow the event when its target has the component.
    #[must_use]
    pub fn if_target_is<C: Component>(self) -> terms::Modification {
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(self.restriction),
            change: terms::Change::Allow {
                holder: self.holder.into(),
                when: card_text::has::<C>().of(self.other),
            },
        })
    }
}

#[rustfmt::skip]
impl AssignedDamageAmount {
    #[must_use]
    pub const fn greater_than(self, threshold: i32) -> logic::Condition {
        events::AssignCombatDamage::AMOUNT.is_amount(card_text::greater_than(threshold))
    }
}

#[cfg(test)]
mod tests {
    use crate::ASSIGNS_AGAIN;
    use crate::FIRST_COMBAT_DAMAGE_STEP;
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
            .past(events::assign_combat_damage::NOT_A_BLOCKER)
            .if_target_is::<terms::Player>();
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::assign_combat_damage::NOT_A_BLOCKER),
                change: terms::Change::Allow {
                    holder: events::AssignCombatDamage::SOURCE.into(),
                    when: card_text::has::<terms::Player>().of(events::AssignCombatDamage::TARGET),
                },
            })
        );

        let built = THIS
            .counts_as(terms::LETHAL_DAMAGE)
            .when(card_text::assigning_combat_damage().greater_than(0));
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Definition(terms::LETHAL_DAMAGE),
                change: terms::Change::Allow {
                    holder: events::AssignCombatDamage::SOURCE.into(),
                    when: events::AssignCombatDamage::AMOUNT
                        .is_amount(logic::Comparison::GreaterThan(0)),
                },
            })
        );

        let built = THIS.joins(FIRST_COMBAT_DAMAGE_STEP);
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Definition(FIRST_COMBAT_DAMAGE_STEP),
                change: terms::Change::Allow {
                    holder: events::JoinCombatDamageStep::CREATURE.into(),
                    when: logic::Condition::True,
                },
            })
        );

        let built = THIS.joins(ASSIGNS_AGAIN);
        assert_eq!(
            built,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Definition(ASSIGNS_AGAIN),
                change: terms::Change::Allow {
                    holder: events::JoinCombatDamageStep::CREATURE.into(),
                    when: logic::Condition::True,
                },
            })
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
            definition: terms::LETHAL_DAMAGE,
        }
        .when(AssignedDamageAmount.greater_than(0));
        assert_eq!(
            counted,
            THIS.counts_as(terms::LETHAL_DAMAGE)
                .when(card_text::assigning_combat_damage().greater_than(0))
        );

        let may = MayPermission {
            holder: events::AssignCombatDamage::SOURCE,
            other: events::AssignCombatDamage::TARGET,
        };
        let past = may.past(events::assign_combat_damage::NOT_A_BLOCKER);
        assert_eq!(past.holder, events::AssignCombatDamage::SOURCE);
        assert_eq!(past.other, events::AssignCombatDamage::TARGET);
        assert_eq!(
            past.if_target_is::<terms::Player>(),
            THIS.may(&card_text::assign_combat_damage())
                .past(events::assign_combat_damage::NOT_A_BLOCKER)
                .if_target_is::<terms::Player>()
        );
    }
}
