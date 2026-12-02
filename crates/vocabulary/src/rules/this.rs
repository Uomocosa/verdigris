use crate::abilities;
use crate::effects;
use crate::effects::traits::gets::Gets;
use crate::keywords;
use crate::rules;
use crate::rules::traits::dealt::Dealt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct This;

#[rustfmt::skip]
impl This {
    #[must_use]
    pub const fn dies(self) -> abilities::TriggerEvent { abilities::TriggerEvent::Dies }
    #[must_use]
    pub fn as_<E: rules::traits::event::Event>(self, holder: rules::ArgId) -> rules::EventRule {
        rules::EventRule::new::<E>(holder)
    }

    #[must_use]
    pub const fn attacks(self) -> abilities::TriggerEvent { abilities::TriggerEvent::Attacks }
    #[must_use]
    pub const fn attacks_alone(self) -> abilities::TriggerEvent {
        abilities::TriggerEvent::AttacksAlone
    }
    #[must_use]
    pub const fn attacks_and_isnt_blocked(self) -> abilities::TriggerEvent {
        abilities::TriggerEvent::AttacksAndIsntBlocked
    }
    #[must_use]
    pub const fn blocks(self) -> abilities::TriggerEvent { abilities::TriggerEvent::Blocks }
    #[must_use]
    pub fn blocks_a_creature_with(
        self,
        keyword: impl Into<keywords::KeywordId>,
    ) -> abilities::TriggerEvent {
        abilities::TriggerEvent::BlocksACreatureWith(effects::Filter::has_keyword(keyword.into()))
    }
    #[must_use]
    pub const fn becomes_blocked(self) -> abilities::TriggerEvent {
        abilities::TriggerEvent::BecomesBlocked
    }
    #[must_use]
    pub fn deals<D: Dealt>(self, dealt: D) -> D::Builder { dealt.build() }
    #[must_use]
    pub fn get(self, got: impl Gets) -> effects::Effect { effects::get(got).to(self) }
    #[must_use]
    pub fn gain(self, kw: keywords::Keyword) -> effects::Effect { effects::gain(kw).to(self) }
}

#[cfg(test)]
mod tests {
    use crate::abilities;
    use crate::effects;
    use crate::keywords;
    use crate::rules;
    use crate::rules::PLAYER;

    use super::This;

    #[test]
    fn test_usage() {
        assert_eq!(This.dies(), abilities::TriggerEvent::Dies);
        assert_eq!(This.attacks(), abilities::TriggerEvent::Attacks);
        assert_eq!(This.attacks_alone(), abilities::TriggerEvent::AttacksAlone);
        assert_eq!(
            This.attacks_and_isnt_blocked(),
            abilities::TriggerEvent::AttacksAndIsntBlocked
        );
        assert_eq!(This.blocks(), abilities::TriggerEvent::Blocks);
        assert_eq!(
            This.blocks_a_creature_with(keywords::Keyword::from_plain(
                keywords::KeywordId("702.9/flying"),
                Vec::new,
            )),
            abilities::TriggerEvent::BlocksACreatureWith(effects::Filter::has_keyword(
                keywords::KeywordId("702.9/flying")
            )),
        );
        assert_eq!(
            This.becomes_blocked(),
            abilities::TriggerEvent::BecomesBlocked
        );
        assert_eq!(
            This.deals(rules::COMBAT_DAMAGE).to(rules::a(PLAYER)),
            abilities::TriggerEvent::DealsDamage {
                combat: true,
                to: rules::Players::All,
            }
        );
    }
}
