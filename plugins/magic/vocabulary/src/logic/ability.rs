use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::From;

/// 113.3.
///
/// There are four general categories of abilities:
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, serde::Serialize, serde::Deserialize)]
pub enum Ability {
    Spell(Box<logic::Effect>),
    Triggered(Box<terms::TriggeredAbility>),
    Static(terms::StaticAbility),
    Activated(Box<terms::ActivatedAbility>),
}

impl From<logic::Effect> for Ability {
    fn from(effect: logic::Effect) -> Self {
        Self::Spell(Box::new(effect))
    }
}

impl From<logic::CostOrEffect> for Ability {
    fn from(action: logic::CostOrEffect) -> Self {
        Self::Spell(Box::new(action.effect))
    }
}

impl From<terms::TriggeredAbility> for Ability {
    fn from(ability: terms::TriggeredAbility) -> Self {
        Self::Triggered(Box::new(ability))
    }
}

impl From<terms::ActivatedAbility> for Ability {
    fn from(ability: terms::ActivatedAbility) -> Self {
        Self::Activated(Box::new(ability))
    }
}

impl From<logic::Keyword> for Ability {
    fn from(keyword: logic::Keyword) -> Self {
        Self::Static(terms::StaticAbility::Keyword(keyword))
    }
}

impl From<terms::Continuous> for Ability {
    fn from(ability: terms::Continuous) -> Self {
        Self::Static(terms::StaticAbility::Continuous(Box::new(ability)))
    }
}

impl From<terms::Replacement> for Ability {
    fn from(replacement: terms::Replacement) -> Self {
        Self::Static(terms::StaticAbility::Replacement(replacement))
    }
}

impl Ability {
    /// True when this ability holds a cost with an unpayable part (118.3).
    #[must_use]
    pub fn has_unpayable_cost(&self) -> bool {
        match self {
            Self::Spell(effect) => terms::Modification::Spell(effect.clone()).has_unpayable_cost(),
            Self::Triggered(triggered) => {
                terms::Modification::Triggered(triggered.clone()).has_unpayable_cost()
            }
            Self::Activated(activated) => {
                terms::Modification::Activated(activated.clone()).has_unpayable_cost()
            }
            Self::Static(terms::StaticAbility::Continuous(continuous)) => {
                terms::Modification::Continuous(continuous.clone()).has_unpayable_cost()
            }
            Self::Static(terms::StaticAbility::Keyword(keyword)) => {
                keyword.abilities().iter().any(terms::Modification::has_unpayable_cost)
            }
            Self::Static(terms::StaticAbility::Replacement(terms::Replacement::Rule(rule))) => {
                terms::Modification::Rule(rule.as_ref().clone()).has_unpayable_cost()
            }
        }
    }

    /// The layered change gaining this ability (613.1f, layer 6). A keyword keeps the
    /// `GainKeyword` shape its rules read; any other ability is gained as an ability.
    pub(crate) fn gain_layered(self) -> terms::Layered {
        match self {
            Self::Static(terms::StaticAbility::Keyword(keyword)) => {
                terms::Layered::GainKeyword(keyword)
            }
            ability => terms::Layered::GainAbilities(vec![ability]),
        }
    }

    /// The lasting effect gaining this ability (611.2a): the same two shapes as
    /// [`Ability::gain_layered`].
    pub(crate) fn gain_kind(self) -> terms::EffectKind {
        match self.gain_layered() {
            terms::Layered::GainKeyword(keyword) => terms::EffectKind::GainKeyword(keyword),
            layered => {
                terms::EffectKind::ApplyModification(terms::Modification::Characteristic(layered))
            }
        }
    }

    /// Stamps the instance of keyword `id` onto this ability's paid-cost reads (702.157b). A
    /// bare keyword ability carries no reads of its own; its abilities are stamped when they
    /// are expanded (`Keyword::abilities_with_instance`).
    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {
        match self {
            Self::Spell(effect) => effect.stamp_paid_instance(id, instance),
            Self::Triggered(ability) => ability.stamp_paid_instance(id, instance),
            Self::Activated(ability) => ability.stamp_paid_instance(id, instance),
            Self::Static(terms::StaticAbility::Continuous(continuous)) => {
                continuous.stamp_paid_instance(id, instance);
            }
            Self::Static(terms::StaticAbility::Replacement(terms::Replacement::Rule(change))) => {
                change.stamp_paid_instance(id, instance);
            }
            Self::Static(_) => {}
        }
    }
}

#[atomic_delegates]
impl Ability {
    #[must_use]
    pub fn with_card(self, card: &'static str) -> Self {}

    /// The zone this ability states it functions from (113.6b, 702.178b), if any:
    /// an activated ability's zone (`.from(..)`), a triggered or continuous ability's
    /// `functions_in(..)`. A keyword, replacement or spell ability names no single zone here.
    pub(crate) fn stated_zone(&self) -> Option<terms::ZoneName> {}
}

#[cfg(test)]
mod tests {
    use crate::ENTER;
    use crate::PLAYER;
    use crate::THIS;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::events;

    use super::Ability;

    #[test]
    fn test_usage() {
        let stamped =
            Ability::from(card_text::all(PLAYER).cant::<events::Draw>(events::Draw::PLAYER))
                .with_card("test_card");
        let logic::Ability::Static(terms::StaticAbility::Continuous(continuous)) = stamped else {
            panic!("with_card keeps a continuous ability");
        };
        let terms::Modification::Rule(terms::RuleChange {
            change: terms::Change::Restrict { restriction, .. },
            ..
        }) = &continuous.modification
        else {
            panic!("a cant ability restricts an event");
        };
        assert_eq!(restriction.id.card, "test_card");
        let unpayable = Ability::from(card_text::activated(
            card_text::exile(card_text::one(card_text::creature())),
            card_text::draw(1),
        ));
        assert!(
            unpayable.has_unpayable_cost(),
            "an activated ability whose cost has no cost form is unpayable"
        );
        let payable = Ability::from(card_text::activated(
            card_text::tap(THIS),
            card_text::draw(1),
        ));
        assert!(
            !payable.has_unpayable_cost(),
            "a payable activated cost is not unpayable"
        );
        let granted = Ability::from(card_text::whenever(THIS.provided(ENTER), |_| {
            logic::Effect::from_kind(terms::EffectKind::ApplyModification(
                terms::Modification::Characteristic(terms::Layered::GainAbilities(vec![
                    Ability::from(card_text::activated(
                        card_text::exile(card_text::one(card_text::creature())),
                        card_text::draw(1),
                    )),
                ])),
            ))
        }));
        assert!(
            granted.has_unpayable_cost(),
            "a triggered ability granting an unpayable activated ability is unpayable"
        );
    }
}
