use crate::logic;
use crate::terms;

/// What a `gain` gives: one ability, or a list of abilities as one gain.
///
/// A keyword gains as `GainKeyword`, any other single ability as a one-item
/// `GainAbilities` list, and a list as that list; see `Ability::gain_kind`.
pub trait Gains {
    #[must_use]
    fn gain_kind(self) -> terms::EffectKind;
}

impl Gains for logic::Ability {
    fn gain_kind(self) -> terms::EffectKind {
        self.gain_kind()
    }
}

impl Gains for logic::Keyword {
    fn gain_kind(self) -> terms::EffectKind {
        logic::Ability::from(self).gain_kind()
    }
}

impl Gains for terms::Continuous {
    fn gain_kind(self) -> terms::EffectKind {
        logic::Ability::from(self).gain_kind()
    }
}

impl Gains for terms::ActivatedAbility {
    fn gain_kind(self) -> terms::EffectKind {
        logic::Ability::from(self).gain_kind()
    }
}

impl Gains for terms::TriggeredAbility {
    fn gain_kind(self) -> terms::EffectKind {
        logic::Ability::from(self).gain_kind()
    }
}

impl Gains for terms::Replacement {
    fn gain_kind(self) -> terms::EffectKind {
        logic::Ability::from(self).gain_kind()
    }
}

impl Gains for logic::Effect {
    fn gain_kind(self) -> terms::EffectKind {
        logic::Ability::from(self).gain_kind()
    }
}

#[cfg(test)]
mod tests {
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::Gains;

    #[test]
    fn test_usage() {
        assert_eq!(
            keywords::vigilance().gain_kind(),
            terms::EffectKind::GainKeyword(keywords::vigilance()),
            "one keyword keeps its GainKeyword shape"
        );
        let ability = logic::Ability::from(keywords::vigilance());
        assert_eq!(
            ability.clone().gain_kind(),
            terms::EffectKind::GainKeyword(keywords::vigilance())
        );
        assert_eq!(
            terms::Abilities(vec![ability]).gain_kind(),
            terms::EffectKind::ApplyModification(terms::Modification::Characteristic(
                terms::Layered::GainAbilities(vec![logic::Ability::from(keywords::vigilance())])
            )),
            "a list gains as one GainAbilities list"
        );
    }
}
