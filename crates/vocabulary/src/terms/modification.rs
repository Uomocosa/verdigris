use atomic_delegate_macros::atomic_delegates;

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
    /// A keyword's spell ability that happens before the spell's own instructions (702.174j:
    /// “the effect of a gift ability always happens before any other spell abilities of the
    /// card”). Read into the spell's characteristics like `Spell`, before its own instructions.
    SpellBefore(Box<logic::Effect>),
    /// A keyword's static ability of a permanent performed any time its condition holds
    /// (702.131b: “Any time you control ten or more permanents and you don’t have the city’s
    /// blessing, you get the city’s blessing for the rest of the game”). Read into the
    /// permanent's characteristics; the engine rule in the settle slot that owns it checks
    /// the condition and performs the effect.
    AnyTime(Box<terms::AnyTime>),
    /// A keyword's static ability performed as a state-based action any time its
    /// condition holds (702.179a: "This is a state-based action."). Read into the
    /// permanent's characteristics; the one generic reader in the state-based pass
    /// (704.3) checks the condition and performs the effect.
    StateBased(Box<terms::StateBased>),
    /// A cost the ability grants (118.8, 118.9; 601.2b, 601.2f): one `ActionCost` whole,
    /// paid rather than the mana cost or on top of it (`ActionCost::rather_than`), read from
    /// the object's abilities as layered (613.1f), printed or granted. The enclosing keyword
    /// stamps its id and instance onto the cost (`Keyword::abilities_with_instance`), since
    /// the builder that writes the cost does not name it.
    Cost(Box<terms::ActionCost>),
    /// 612: a text-changing effect on a spell (702.96a overload, 702.148a cleave),
    /// held only while its cost was paid. Read by
    /// `terms::CastForm::considered_definition` (601.3e), never by keyword id.
    TextChange(Box<terms::TextChange>),
    /// How many modes the spell's controller chooses as the spell is cast (702.172a spree:
    /// “Choose one or more modes”; 702.183a tiered: “Choose one”; 601.2b, 700.2). A keyword
    /// or other ability says it with `choose_mode_count(..)`; the casting rule reads it from
    /// whatever ability says it, never from a keyword id, and a spell with no such ability
    /// keeps the count its own text prints (`choose_modes(modes, count)`).
    ModeCount(terms::ModeCount),
}

/// What a line of a `#[keyword(..)]` body gives.
///
/// One ability, or several at once (`MayCastFrom::with(..)` gives the permission and
/// its additional cost, 702.81a, 702.133a). The macro splices each line's
/// modifications into the keyword's abilities.
pub trait IntoModifications {
    fn into_modifications(self) -> Vec<Modification>;
}

#[rustfmt::skip]
impl IntoModifications for Modification {
    fn into_modifications(self) -> Vec<Modification> {
        vec![self]
    }
}

#[rustfmt::skip]
impl IntoModifications for Vec<Modification> {
    fn into_modifications(self) -> Vec<Modification> {
        self
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::Effect {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::CostOrEffect {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::Additional {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::RatherThan {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::CastPrototyped {
    fn into_modifications(self) -> Vec<Modification> {
        vec![self.into()]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::MayCastFrom {
    fn into_modifications(self) -> Vec<Modification> {
        self.build().into_iter().collect()
    }
}

#[rustfmt::skip]
impl IntoModifications for terms::TriggeredAbility {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for terms::ActivatedAbility {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for terms::Continuous {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for terms::Replacement {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for terms::OptionalEntering {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[atomic_delegates]
impl Modification {
    pub(crate) fn stamp_instance(&mut self, id: terms::KeywordId, instance: u32) {}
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

impl Modification {
    /// True when a cost inside this modification holds [`logic::Cost::unpayable_part`]:
    /// an action with no cost form placed where a cost is wanted (118.3), so the cost
    /// can never be paid. No keyword or card definition may carry one.
    #[must_use]
    pub fn has_unpayable_cost(&self) -> bool {
        let modification = self;
        modification_has_unpayable_cost(modification)
    }
}

fn modification_has_unpayable_cost(modification: &Modification) -> bool {
    match modification {
        Modification::Characteristic(layered) => layered_has_unpayable_cost(layered),
        Modification::Rule(rule) => change_has_unpayable_cost(&rule.change),
        Modification::Continuous(continuous) => {
            modification_has_unpayable_cost(&continuous.modification)
        }
        Modification::Triggered(triggered) => triggered_has_unpayable_cost(triggered),
        Modification::Activated(activated) => activated_has_unpayable_cost(activated),
        Modification::Spell(effect) | Modification::SpellBefore(effect) => {
            effect_has_unpayable_cost(effect)
        }
        Modification::AnyTime(any_time) => effect_has_unpayable_cost(&any_time.then),
        Modification::StateBased(state_based) => effect_has_unpayable_cost(&state_based.then),
        Modification::Cost(cost) => cost.pay.has_unpayable_part(),
        Modification::TextChange(_) | Modification::ModeCount(_) => false,
    }
}

fn layered_has_unpayable_cost(layered: &terms::Layered) -> bool {
    match layered {
        terms::Layered::GainKeyword(keyword) | terms::Layered::LoseKeyword(keyword) => {
            keyword.abilities().iter().any(modification_has_unpayable_cost)
        }
        terms::Layered::GainAbilities(abilities) => {
            abilities.iter().any(ability_has_unpayable_cost)
        }
        _ => false,
    }
}

fn ability_has_unpayable_cost(ability: &logic::Ability) -> bool {
    match ability {
        logic::Ability::Spell(effect) => effect_has_unpayable_cost(effect),
        logic::Ability::Triggered(triggered) => triggered_has_unpayable_cost(triggered),
        logic::Ability::Activated(activated) => activated_has_unpayable_cost(activated),
        logic::Ability::Static(terms::StaticAbility::Continuous(continuous)) => {
            modification_has_unpayable_cost(&continuous.modification)
        }
        logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) => {
            keyword.abilities().iter().any(modification_has_unpayable_cost)
        }
        logic::Ability::Static(terms::StaticAbility::Replacement(replacement)) => {
            let terms::Replacement::Rule(rule) = replacement;
            change_has_unpayable_cost(&rule.change)
        }
    }
}

fn triggered_has_unpayable_cost(triggered: &terms::TriggeredAbility) -> bool {
    effect_has_unpayable_cost(&triggered.effect)
}

fn activated_has_unpayable_cost(activated: &terms::ActivatedAbility) -> bool {
    match activated {
        terms::ActivatedAbility::Mana { cost, .. } => cost.has_unpayable_part(),
        terms::ActivatedAbility::Effect { cost, effect, .. } => {
            cost.has_unpayable_part() || effect_has_unpayable_cost(effect)
        }
    }
}

fn change_has_unpayable_cost(change: &terms::Change) -> bool {
    match change {
        terms::Change::Instead { then, .. } | terms::Change::Hook { then, .. } => {
            let terms::Then::Effects(effects) = then;
            effects.iter().any(effect_has_unpayable_cost)
        }
        terms::Change::Modify { modification, .. } => entering_has_unpayable_cost(modification),
        terms::Change::MayPay { with, .. } => *with == logic::Cost::unpayable_part(),
        _ => false,
    }
}

fn entering_has_unpayable_cost(modification: &terms::EnteringModification) -> bool {
    match modification {
        terms::EnteringModification::AsEnters { then, .. } => entering_has_unpayable_cost(then),
        terms::EnteringModification::Optional {
            modification,
            otherwise,
            ..
        } => {
            entering_has_unpayable_cost(modification)
                || otherwise.as_deref().is_some_and(effect_has_unpayable_cost)
        }
        _ => false,
    }
}

fn effect_has_unpayable_cost(effect: &logic::Effect) -> bool {
    kind_has_unpayable_cost(&effect.kind)
        || effect.follow_ups.iter().flatten().any(kind_has_unpayable_cost)
        || effect.then.as_deref().is_some_and(effect_has_unpayable_cost)
}

fn kind_has_unpayable_cost(kind: &terms::EffectKind) -> bool {
    match kind {
        terms::EffectKind::CastForAlternativeCost(cost) => cost.pay.has_unpayable_part(),
        terms::EffectKind::Modes(modes) => {
            modes.mode_costs.iter().any(|cost| cost.pay.has_unpayable_part())
                || modes.modes.iter().any(effect_has_unpayable_cost)
        }
        terms::EffectKind::ApplyModification(modification) => {
            modification_has_unpayable_cost(modification)
        }
        terms::EffectKind::CreateDelayedTrigger(triggered) => {
            triggered_has_unpayable_cost(triggered)
        }
        terms::EffectKind::Each(_, kind) => kind_has_unpayable_cost(kind),
        terms::EffectKind::Conditional {
            then, otherwise, ..
        } => kind_has_unpayable_cost(then) || kind_has_unpayable_cost(otherwise),
        terms::EffectKind::MayOrElse { then, otherwise } => {
            effect_has_unpayable_cost(then) || effect_has_unpayable_cost(otherwise)
        }
        terms::EffectKind::Search {
            then: Some(effect), ..
        }
        | terms::EffectKind::ExileFromTop {
            then: Some(effect), ..
        }
        | terms::EffectKind::RevealTop {
            then: Some(effect), ..
        }
        | terms::EffectKind::LookAtTop {
            then: Some(effect), ..
        } => effect_has_unpayable_cost(effect),
        terms::EffectKind::GainKeyword(keyword) => {
            keyword.abilities().iter().any(modification_has_unpayable_cost)
        }
        _ => false,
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

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::Modification;

    #[test]
    fn test_usage() {
        let mut cost =
            terms::ActionCost::optional(terms::KeywordId("test/cost"), logic::Mana::default());
        assert!(!Modification::Cost(Box::new(cost.clone())).has_unpayable_cost());
        cost.pay = logic::Cost::not_a_cost();
        assert!(Modification::Cost(Box::new(cost)).has_unpayable_cost());
    }
}
