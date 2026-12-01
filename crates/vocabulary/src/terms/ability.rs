use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::From;

use crate::effects;

#[derive(Debug, Clone, PartialEq, Eq, From)]
pub enum Ability {
    Spell(effects::Effect),
    Triggered(terms::TriggeredAbility),
    Static(terms::StaticAbility),
    Activated(terms::ActivatedAbility),
}

impl From<terms::Keyword> for Ability {
    fn from(keyword: terms::Keyword) -> Self {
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

#[atomic_delegates]
impl Ability {
    #[must_use]
    pub fn with_card(self, card: &'static str) -> Self {}
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::rules::PLAYER;

    use super::Ability;

    #[test]
    fn test_usage() {
        let stamped =
            Ability::from(card_text::all(PLAYER).cant::<events::Draw>(events::Draw::PLAYER))
                .with_card("test_card");
        let terms::Ability::Static(terms::StaticAbility::Continuous(continuous)) = stamped else {
            panic!("with_card keeps a continuous ability");
        };
        let effects::Modification::Rule(rules::RuleChange {
            change: rules::Change::Restrict { restriction, .. },
            ..
        }) = &continuous.modification
        else {
            panic!("a cant ability restricts an event");
        };
        assert_eq!(restriction.id.card, "test_card");
    }
}
