use crate::logic;
use crate::terms;

/// A change an ability makes to an object or to a rule.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Modification {
    Characteristic(terms::Layered),
    Rule(terms::RuleChange),
    /// A keyword's static ability that applies to the objects its filter names (e.g. 702.89a's
    /// “enchanted permanent”), not to the keyword's holder.
    Continuous(Box<terms::Continuous>),
    Triggered(Box<terms::TriggeredAbility>),
    Activated(Box<terms::ActivatedAbility>),
    /// A keyword's spell ability (113.3a): an effect the spell carries as it resolves, after its
    /// own instructions. Read into the spell's characteristics, so a copy may leave it out.
    Spell(Box<logic::Effect>),
}

#[rustfmt::skip]
impl From<logic::Effect> for Modification {
    fn from(effect: logic::Effect) -> Self { Self::Spell(Box::new(effect)) }
}

impl Modification {
    /// 607.2b: a replacement whose change exiles (`Instead` with an exile effect) opens a pair.
    #[must_use]
    pub fn exiles_as_replacement(&self) -> bool {
        let Self::Rule(rule) = self else {
            return false;
        };
        let terms::Change::Instead {
            then: terms::Then::Effects(effects),
            ..
        } = &rule.change
        else {
            return false;
        };
        effects
            .iter()
            .flat_map(|effect| std::iter::successors(Some(effect), |node| node.then.as_deref()))
            .any(|node| {
                matches!(
                    node.kind,
                    terms::EffectKind::Exile | terms::EffectKind::ExileObjects(_)
                )
            })
    }
}

#[rustfmt::skip]
impl From<terms::TriggeredAbility> for Modification {
    fn from(ability: terms::TriggeredAbility) -> Self { Self::Triggered(Box::new(ability)) }
}

#[rustfmt::skip]
impl From<terms::ActivatedAbility> for Modification {
    fn from(ability: terms::ActivatedAbility) -> Self { Self::Activated(Box::new(ability)) }
}

#[rustfmt::skip]
impl From<terms::Continuous> for Modification {
    fn from(continuous: terms::Continuous) -> Self { Self::Continuous(Box::new(continuous)) }
}

impl From<terms::Replacement> for Modification {
    fn from(replacement: terms::Replacement) -> Self {
        match replacement {
            terms::Replacement::Rule(change) => Self::Rule(*change),
        }
    }
}
