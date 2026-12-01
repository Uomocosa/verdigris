use crate::effects;
use crate::effects::traits::gets::Gets;
use crate::rules::traits::dealt::Dealt;
use crate::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct This;

#[rustfmt::skip]
impl This {
    #[must_use]
    pub const fn dies(self) -> terms::TriggerEvent { terms::TriggerEvent::Dies }
    #[must_use]
    pub const fn attacks(self) -> terms::TriggerEvent { terms::TriggerEvent::Attacks }
    #[must_use]
    pub const fn attacks_alone(self) -> terms::TriggerEvent {
        terms::TriggerEvent::AttacksAlone
    }
    #[must_use]
    pub const fn attacks_and_isnt_blocked(self) -> terms::TriggerEvent {
        terms::TriggerEvent::AttacksAndIsntBlocked
    }
    #[must_use]
    pub const fn blocks(self) -> terms::TriggerEvent { terms::TriggerEvent::Blocks }
    #[must_use]
    pub fn blocks_a_creature_with(
        self,
        keyword: impl Into<terms::KeywordId>,
    ) -> terms::TriggerEvent {
        terms::TriggerEvent::BlocksACreatureWith(effects::Filter::has_keyword(keyword.into()))
    }
    #[must_use]
    pub const fn becomes_blocked(self) -> terms::TriggerEvent {
        terms::TriggerEvent::BecomesBlocked
    }
    #[must_use]
    pub fn deals<D: Dealt>(self, dealt: D) -> D::Builder { dealt.build() }
    #[must_use]
    pub fn get(self, got: impl Gets) -> effects::Effect { effects::get(got).to(self) }
    #[must_use]
    pub fn gain(self, kw: terms::Keyword) -> effects::Effect { effects::gain(kw).to(self) }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::effects;
    use crate::rules;
    use crate::rules::PLAYER;

    use super::This;

    #[test]
    fn test_usage() {
        assert_eq!(This.dies(), terms::TriggerEvent::Dies);
        assert_eq!(This.attacks(), terms::TriggerEvent::Attacks);
        assert_eq!(This.attacks_alone(), terms::TriggerEvent::AttacksAlone);
        assert_eq!(
            This.attacks_and_isnt_blocked(),
            terms::TriggerEvent::AttacksAndIsntBlocked
        );
        assert_eq!(This.blocks(), terms::TriggerEvent::Blocks);
        assert_eq!(
            This.blocks_a_creature_with(terms::Keyword::from_plain(
                terms::KeywordId("702.9/flying"),
                |_| Vec::new(),
            )),
            terms::TriggerEvent::BlocksACreatureWith(effects::Filter::has_keyword(
                terms::KeywordId("702.9/flying")
            )),
        );
        assert_eq!(This.becomes_blocked(), terms::TriggerEvent::BecomesBlocked);
        assert_eq!(
            This.deals(rules::COMBAT_DAMAGE).to(rules::a(PLAYER)),
            terms::TriggerEvent::DealsDamage {
                combat: true,
                to: rules::Players::All,
            }
        );
    }
}
