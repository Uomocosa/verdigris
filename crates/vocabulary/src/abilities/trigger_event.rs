use crate::logic;
use atomic_delegate_macros::atomic_delegates;

use crate::abilities;
use crate::effects;
use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TriggerEvent {
    CastSpell(effects::Filter),
    Enters(effects::Filter),
    BeginningOfStep(logic::Step, rules::Players),
    BeginningOfNextCleanup,
    Attacks,
    AttacksAlone,
    AttacksAndIsntBlocked,
    CreatureAttacks(effects::Filter),
    Blocks,
    BlocksACreatureWith(effects::Filter),
    BecomesBlocked,
    GainLife(rules::Players),
    DealsDamage { combat: bool, to: rules::Players },
    Dies,
}

impl TriggerEvent {
    #[must_use]
    pub const fn beginning_of_next_cleanup() -> Self {
        Self::BeginningOfNextCleanup
    }
}

#[atomic_delegates]
impl TriggerEvent {
    #[must_use]
    pub const fn if_(self, condition: rules::Condition) -> abilities::Trigger {}
}

#[cfg(test)]
mod tests {
    use crate::UPKEEP;
    use crate::YOU;
    use crate::abilities;
    use crate::effects;
    use crate::rules;
    use crate::rules::PLAYER;

    #[test]
    fn test_usage() {
        let trigger = abilities::TriggerEvent::BeginningOfStep(UPKEEP, YOU.into())
            .if_(rules::life().of(YOU).is(rules::Value(40).or_more()));
        assert_eq!(
            trigger,
            abilities::Trigger {
                event: abilities::TriggerEvent::BeginningOfStep(UPKEEP, YOU.into()),
                intervening_if: Some(rules::life().of(YOU).is(rules::Value(40).or_more())),
            }
        );
        assert_eq!(
            abilities::TriggerEvent::beginning_of_next_cleanup(),
            abilities::TriggerEvent::BeginningOfNextCleanup
        );
        assert_eq!(
            YOU.gains_life(),
            abilities::TriggerEvent::GainLife(rules::Players::You)
        );
        assert_eq!(
            abilities::DealsDamage(true).to(rules::a(PLAYER)),
            abilities::TriggerEvent::DealsDamage {
                combat: true,
                to: rules::Players::All,
            }
        );
        assert_eq!(
            effects::creature().attacks(),
            abilities::TriggerEvent::CreatureAttacks(effects::creature())
        );
        assert_eq!(
            crate::THIS.attacks_and_isnt_blocked(),
            abilities::TriggerEvent::AttacksAndIsntBlocked
        );
        assert_eq!(
            effects::creature_spell().cast(),
            abilities::TriggerEvent::CastSpell(effects::creature_spell())
        );
    }
}
