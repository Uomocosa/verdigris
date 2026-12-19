use crate::cards;
use crate::effects;

pub fn with_effects(
    mut characteristics: cards::Characteristics,
    effects: &[effects::ContinuousEffect],
) -> cards::Characteristics {
    let mut layered: Vec<(&effects::Layered, u64)> = effects
        .iter()
        .filter_map(|effect| match &effect.modification {
            effects::Modification::Characteristic(modification) => {
                Some((modification, effect.timestamp))
            }
            _ => None,
        })
        .collect();
    layered.sort_by_key(|(modification, timestamp)| (modification.layer(), *timestamp));
    for (modification, _) in layered {
        characteristics = characteristics.with_layered(modification);
    }
    characteristics
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::cards;
    use crate::effects;
    use crate::keywords;
    use crate::testing;

    use super::with_effects;

    #[test]
    fn test_usage() {
        let bears = (testing::GRIZZLY_BEARS.definition)();
        let from_printed_value = cards::Characteristics::from_printed(&bears, true);
        assert_eq!(
            with_effects(from_printed_value.clone(), &[]).power_toughness,
            Some(cards::PowerToughness {
                power: 2,
                toughness: 2
            })
        );
        let effect = effects::ContinuousEffect {
            affected: Entity::PLACEHOLDER,
            source: None,
            modification: effects::Modification::Characteristic(effects::Layered::ModifyPT {
                power: 1,
                toughness: 3,
            }),
            until: effects::Duration::UntilEndOfTurn,
            timestamp: 0,
        };
        assert_eq!(
            with_effects(from_printed_value.clone(), std::slice::from_ref(&effect)).power_toughness,
            Some(cards::PowerToughness {
                power: 3,
                toughness: 5
            })
        );
        let spell = cards::instant("Murder", cards::Cost::default());
        assert_eq!(
            with_effects(
                cards::Characteristics::from_printed(&spell, true),
                std::slice::from_ref(&effect)
            )
            .power_toughness,
            None
        );
        let grant = effects::ContinuousEffect {
            affected: Entity::PLACEHOLDER,
            source: None,
            modification: effects::Modification::Characteristic(effects::Layered::GainKeyword(
                keywords::flying(),
            )),
            until: effects::Duration::UntilEndOfTurn,
            timestamp: 0,
        };
        let granted = with_effects(from_printed_value.clone(), &[grant]);
        assert!(granted.keywords.contains(&keywords::flying()));
        assert_eq!(
            granted.power_toughness,
            Some(cards::PowerToughness {
                power: 2,
                toughness: 2
            })
        );
        let recolor = effects::ContinuousEffect {
            affected: Entity::PLACEHOLDER,
            source: None,
            modification: effects::Modification::Characteristic(effects::Layered::BecomeColor(
                vec![cards::Color::Blue],
            )),
            until: effects::Duration::UntilEndOfTurn,
            timestamp: 1,
        };
        let recoloured = with_effects(from_printed_value, &[recolor]);
        assert_eq!(recoloured.colors, vec![cards::Color::Blue]);
        assert_eq!(
            recoloured.power_toughness,
            Some(cards::PowerToughness {
                power: 2,
                toughness: 2
            })
        );
    }

    #[test]
    fn sets_apply_before_modifies_whatever_the_timestamps() {
        let bears = (testing::GRIZZLY_BEARS.definition)();
        let from_printed_value = cards::Characteristics::from_printed(&bears, true);
        let set_base = |timestamp| effects::ContinuousEffect {
            affected: Entity::PLACEHOLDER,
            source: None,
            modification: effects::Modification::Characteristic(
                effects::Layered::SetPowerToughness {
                    power: 0,
                    toughness: 0,
                },
            ),
            until: effects::Duration::UntilEndOfTurn,
            timestamp,
        };
        let modify = effects::ContinuousEffect {
            affected: Entity::PLACEHOLDER,
            source: None,
            modification: effects::Modification::Characteristic(effects::Layered::ModifyPT {
                power: 3,
                toughness: 3,
            }),
            until: effects::Duration::UntilEndOfTurn,
            timestamp: 1,
        };
        let layered = with_effects(from_printed_value, &[set_base(0), modify, set_base(2)]);
        assert_eq!(
            layered.power_toughness,
            Some(cards::PowerToughness {
                power: 3,
                toughness: 3
            }),
            "613.4b/613.4c: sets (7b) apply before modifies (7c), whatever their timestamps"
        );
    }

    #[test]
    fn losing_a_keyword_removes_it_from_characteristics() {
        let bears = (testing::GRIZZLY_BEARS.definition)();
        let from_printed_value = cards::Characteristics::from_printed(&bears, true);
        let gain = effects::ContinuousEffect {
            affected: Entity::PLACEHOLDER,
            source: None,
            modification: effects::Modification::Characteristic(effects::Layered::GainKeyword(
                keywords::flying(),
            )),
            until: effects::Duration::UntilEndOfTurn,
            timestamp: 0,
        };
        let lose = effects::ContinuousEffect {
            affected: Entity::PLACEHOLDER,
            source: None,
            modification: effects::Modification::Characteristic(effects::Layered::LoseKeyword(
                keywords::flying(),
            )),
            until: effects::Duration::UntilEndOfTurn,
            timestamp: 1,
        };
        let removed = with_effects(from_printed_value, &[gain, lose]);
        assert!(!removed.keywords.contains(&keywords::flying()));
        assert_eq!(
            removed.power_toughness,
            Some(cards::PowerToughness {
                power: 2,
                toughness: 2
            })
        );
    }

    #[test]
    fn a_later_gain_reapplies_a_keyword_after_a_loss() {
        let bears = (testing::GRIZZLY_BEARS.definition)();
        let from_printed_value = cards::Characteristics::from_printed(&bears, true);
        let lose = effects::ContinuousEffect {
            affected: Entity::PLACEHOLDER,
            source: None,
            modification: effects::Modification::Characteristic(effects::Layered::LoseKeyword(
                keywords::flying(),
            )),
            until: effects::Duration::UntilEndOfTurn,
            timestamp: 0,
        };
        let gain = effects::ContinuousEffect {
            affected: Entity::PLACEHOLDER,
            source: None,
            modification: effects::Modification::Characteristic(effects::Layered::GainKeyword(
                keywords::flying(),
            )),
            until: effects::Duration::UntilEndOfTurn,
            timestamp: 1,
        };
        let regained = with_effects(from_printed_value, &[lose, gain]);
        assert!(regained.keywords.contains(&keywords::flying()));
    }
}
