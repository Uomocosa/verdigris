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
    /// A casting cost the ability grants (118.8, 118.9; 601.2b, 601.2f): the existing
    /// `AlternativeCost` / `AdditionalCost` data whole, read from the object's abilities as
    /// layered (613.1f), printed or granted. The enclosing keyword stamps its id onto the
    /// cost (`Keyword::abilities`), since the builder that writes the cost does not name it.
    CastingCost(Box<terms::CastingCost>),
}

#[rustfmt::skip]
impl From<logic::Effect> for Modification {
    fn from(effect: logic::Effect) -> Self { Self::Spell(Box::new(effect)) }
}

impl Modification {
    /// The enclosing keyword owns a casting cost's id: stamp it onto the cost data, whose
    /// builder (`YOU.may(pay(..)).rather_than(MANA_COST)`) does not name the keyword.
    #[must_use]
    pub(crate) fn stamp_cost_id(mut self, id: terms::KeywordId) -> Self {
        if let Self::CastingCost(cost) = &mut self {
            match &mut **cost {
                terms::CastingCost::Alternative(alternative) => alternative.id = id,
                terms::CastingCost::Additional(additional) => additional.id = id,
            }
        }
        self
    }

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
