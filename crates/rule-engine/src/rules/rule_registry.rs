use std::collections::HashSet;

use atomic_delegate_macros::atomic_delegates;

use crate::rules;

pub struct RuleRegistry {
    pub(crate) events: HashSet<rules::EventId>,
    pub(crate) results: HashSet<rules::ResultId>,
    pub(crate) restrictions: HashSet<rules::RestrictionId>,
    pub(crate) definitions: HashSet<rules::DefinitionId>,
    pub(crate) values: HashSet<rules::RuleId>,
    pub duplicates: Vec<rules::EventId>,
}

#[atomic_delegates]
impl RuleRegistry {
    #[must_use]
    pub fn engine() -> Self {}
}

impl RuleRegistry {
    #[must_use]
    pub fn resolves(&self, target: &rules::Target) -> bool {
        match target {
            rules::Target::Event(id) => self.events.contains(id),
            rules::Target::Result(id) => self.results.contains(id),
            rules::Target::Restriction(key) => self.restrictions.contains(key),
            rules::Target::Definition(id) => self.definitions.contains(id),
            rules::Target::Value(id) => self.values.contains(id),
            rules::Target::CostPattern(pattern) => {
                pattern.events.targets().iter().all(|target| self.resolves(target))
            }
        }
    }
}

#[atomic_delegates]
impl RuleRegistry {
    #[must_use]
    pub(crate) fn keyword_restriction_ids() -> HashSet<rules::RestrictionId> {}

    #[must_use]
    pub(crate) fn engine_ids_and_lists() -> (Vec<rules::EventId>, Vec<Vec<rules::Restriction>>) {}
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::collections::HashSet;

    use crate::abilities;
    use crate::effects;
    use crate::events;
    use crate::keywords;
    use crate::rules;
    use crate::testing;
    use vocabulary::logic;
    use vocabulary::terms;

    #[test]
    fn test_usage() {
        let registry = rules::RuleRegistry::engine();
        assert!(registry.resolves(&rules::Target::event::<events::Draw>()));
        assert!(registry.resolves(&rules::Target::Restriction(events::attack::SUMMONING_SICK)));
        assert!(registry.resolves(&rules::Target::value::<rules::MaximumHandSize>()));
        assert_eq!(registry.duplicates, Vec::<rules::EventId>::new());
        assert!(!registry.resolves(&rules::Target::event::<events::PutCounters>()));
    }

    #[test]
    fn every_fixture_card_targets_something_real() {
        let registry = rules::RuleRegistry::engine();
        for card in testing::ALL_CARDS {
            let definition = (card.definition)();
            for ability in &definition.text {
                let mut modifications = Vec::new();
                if let abilities::Ability::Static(static_ability) = ability {
                    match static_ability {
                        abilities::StaticAbility::Continuous(continuous) => {
                            modifications.push(continuous.modification.clone());
                        }
                        abilities::StaticAbility::Keyword(keyword) => {
                            modifications.extend(keyword.abilities());
                        }
                        abilities::StaticAbility::Replacement(replacement) => {
                            let abilities::Replacement::Rule(change) = replacement;
                            modifications
                                .push(effects::Modification::Rule(change.as_ref().clone()));
                        }
                    }
                }
                for modification in modifications {
                    if let effects::Modification::Rule(change) = modification {
                        assert!(
                            registry.resolves(&change.target),
                            "card {} names dangling target {:?}",
                            card.name,
                            change.target
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_keyword_targets_something_real() {
        let registry = rules::RuleRegistry::engine();
        let mut all_keywords: Vec<logic::Keyword> =
            terms::ALL.iter().copied().map(|build| build()).collect();
        all_keywords.push(keywords::enchant(effects::creature()));
        for keyword in all_keywords {
            for modification in keyword.abilities() {
                if let effects::Modification::Rule(change) = modification {
                    assert!(
                        registry.resolves(&change.target),
                        "keyword {:?} names dangling target {:?}",
                        keyword.id,
                        change.target
                    );
                }
            }
        }
    }

    #[test]
    fn every_fixture_card_restriction_is_stamped_and_unique() {
        for card in testing::ALL_CARDS {
            let definition = (card.definition)();
            let mut stamped = HashSet::new();
            for ability in &definition.text {
                let abilities::Ability::Static(abilities::StaticAbility::Continuous(continuous)) =
                    ability
                else {
                    continue;
                };
                let effects::Modification::Rule(rules::RuleChange {
                    change: rules::Change::Restrict { restriction, .. },
                    ..
                }) = &continuous.modification
                else {
                    continue;
                };
                assert_ne!(
                    restriction.id.card,
                    rules::RestrictionId::UNSET,
                    "card {} has an unstamped restriction",
                    card.name,
                );
                assert!(
                    stamped.insert((restriction.id.kind, restriction.id.event)),
                    "card {} stamps {} on {} twice",
                    card.name,
                    restriction.id.kind,
                    *restriction.id.event,
                );
            }
        }
    }

    #[test]
    fn no_fixture_card_has_two_optional_hooks_on_one_event() {
        for card in testing::ALL_CARDS {
            let definition = (card.definition)();
            let mut may_hooks_by_target = HashMap::new();
            for ability in &definition.text {
                let mut modifications = Vec::new();
                if let abilities::Ability::Static(static_ability) = ability {
                    match static_ability {
                        abilities::StaticAbility::Continuous(continuous) => {
                            modifications.push(continuous.modification.clone());
                        }
                        abilities::StaticAbility::Keyword(keyword) => {
                            modifications.extend(keyword.abilities());
                        }
                        abilities::StaticAbility::Replacement(replacement) => {
                            let abilities::Replacement::Rule(change) = replacement;
                            modifications
                                .push(effects::Modification::Rule(change.as_ref().clone()));
                        }
                    }
                }
                for modification in modifications {
                    if let effects::Modification::Rule(rules::RuleChange { target, change }) =
                        modification
                        && match change {
                            rules::Change::Hook {
                                then: rules::Then::Effects(effects),
                                ..
                            } => effects.iter().any(|effect| effect.may.is_some()),
                            _ => false,
                        }
                    {
                        *may_hooks_by_target.entry(target).or_insert(0) += 1;
                    }
                }
            }
            for (target, count) in &may_hooks_by_target {
                if *target == rules::Target::event::<events::Attack>() {
                    continue;
                }
                assert!(
                    *count <= 1,
                    "card {} has {} optional hooks on {:?}",
                    card.name,
                    count,
                    target
                );
            }
        }
    }

    #[test]
    fn restriction_rule_numbers_occur_in_comprehensive_rules() {
        use crate::events::attack::Attack;

        const RULES_TEXT: &str = include_str!("../../../../docs/MagicCompRules-20250919.txt");
        let keyword_restrictions = [
            keywords::deathtouch().abilities(),
            keywords::defender().abilities(),
            keywords::double_strike().abilities(),
            keywords::first_strike().abilities(),
            keywords::flying().abilities(),
            keywords::haste().abilities(),
            keywords::hexproof().abilities(),
            keywords::indestructible().abilities(),
            keywords::infect().abilities(),
            keywords::lifelink().abilities(),
            keywords::reach().abilities(),
            keywords::trample().abilities(),
            keywords::vigilance().abilities(),
        ]
        .into_iter()
        .flatten()
        .filter_map(|modification| match modification {
            effects::Modification::Rule(change) => match change.change {
                rules::Change::Restrict { restriction, .. } => Some(restriction),
                _ => None,
            },
            effects::Modification::Characteristic(_)
            | effects::Modification::Continuous(_)
            | effects::Modification::Triggered(_)
            | effects::Modification::Activated(_)
            | effects::Modification::Spell(_)
            | effects::Modification::AnyTime(_)
            | effects::Modification::StateBased(_)
            | effects::Modification::TurnBased(_)
            | effects::Modification::TextChange(_)
            | effects::Modification::ModeCount(_)
            | effects::Modification::Targets(_)
            | effects::Modification::MayBeCommanderWith(_)
            | effects::Modification::MayPayBy { .. }
            | effects::Modification::CastBothHalves(_)
            | effects::Modification::Splice(_)
            | effects::Modification::RevealCompanion(_)
            | effects::Modification::SecretlyChosenNames(_)
            | effects::Modification::SectorChoice(_)
            | effects::Modification::Banding(_)
            | effects::Modification::SpecialAction(_)
            | effects::Modification::Cost(_) => None,
        });
        for restriction in rules::Rules::base_restrictions::<events::DeclareBlocker>()
            .into_iter()
            .chain(rules::Rules::base_restrictions::<Attack>())
            .chain(keyword_restrictions)
        {
            let id = restriction.id.to_string();
            if id.starts_with("test/") || id.starts_with("statics/") || id.starts_with("glossary/")
            {
                continue;
            }
            let (rule_number, _) = id.split_once('/').expect("restriction id cites its rule");
            assert!(
                RULES_TEXT.lines().any(|line| line.starts_with(&format!("{rule_number} "))
                    || line.starts_with(&format!("{rule_number}."))),
                "restriction {:?} rule number not found in Comprehensive Rules",
                restriction.id,
            );
        }
    }
}
