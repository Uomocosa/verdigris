use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TriggerEvent {
    CastSpell(logic::Filter),
    Enters(logic::Filter),
    BeginningOfStep(logic::Step, logic::Players),
    BeginningOfNextCleanup,
    Attacks,
    AttacksAlone,
    AttacksAndIsntBlocked,
    CreatureAttacks(logic::Filter),
    Blocks,
    BlocksACreatureWith(logic::Filter),
    BecomesBlocked,
    GainLife(logic::Players),
    DealsDamage { combat: bool, to: logic::Players },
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
    pub const fn if_(self, condition: logic::Condition) -> terms::Trigger {}
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use crate::UPKEEP;
    use crate::YOU;

    #[test]
    fn test_usage() {
        let trigger = terms::TriggerEvent::BeginningOfStep(UPKEEP, YOU.into())
            .if_(card_text::life().of(YOU).is(terms::Value(40).or_more()));
        assert_eq!(
            trigger,
            terms::Trigger {
                event: terms::TriggerEvent::BeginningOfStep(UPKEEP, YOU.into()),
                intervening_if: Some(card_text::life().of(YOU).is(terms::Value(40).or_more())),
            }
        );
        assert_eq!(
            terms::TriggerEvent::beginning_of_next_cleanup(),
            terms::TriggerEvent::BeginningOfNextCleanup
        );
        assert_eq!(
            YOU.gains_life(),
            terms::TriggerEvent::GainLife(logic::Players::You)
        );
        assert_eq!(
            terms::DealsDamage(true).to(card_text::a(PLAYER)),
            terms::TriggerEvent::DealsDamage {
                combat: true,
                to: logic::Players::All,
            }
        );
        assert_eq!(
            card_text::creature().attacks(),
            terms::TriggerEvent::CreatureAttacks(card_text::creature())
        );
        assert_eq!(
            crate::THIS.attacks_and_isnt_blocked(),
            terms::TriggerEvent::AttacksAndIsntBlocked
        );
        assert_eq!(
            card_text::creature_spell().cast(),
            terms::TriggerEvent::CastSpell(card_text::creature_spell())
        );
    }
}
