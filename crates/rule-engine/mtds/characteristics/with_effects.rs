use bevy::prelude::Entity;
use magic_vocabulary::logic;
use magic_vocabulary::terms;

use crate::cards;
use crate::effects;

pub fn with_effects(
    mut characteristics: cards::Characteristics,
    effects: &[effects::ContinuousEffect],
) -> cards::Characteristics {
    let mut layered: Vec<(&effects::Layered, u64, Option<Entity>)> = effects
        .iter()
        .filter_map(|effect| match &effect.modification {
            effects::Modification::Characteristic(modification) => {
                Some((modification, effect.timestamp, effect.source))
            }
            _ => None,
        })
        .collect();
    layered.sort_by_key(|(modification, timestamp, _)| (modification.layer(), *timestamp));
    for (modification, _, source) in layered {
        match (modification, source) {
            (effects::Layered::GainAbilities(abilities), Some(granting)) => {
                for ability in abilities {
                    let ability = match ability {
                        logic::Ability::Triggered(triggered) => {
                            let mut triggered = (**triggered).clone();
                            let bind = |reference: &mut terms::ArgRef| {
                                if *reference == terms::ArgRef::Entity(Entity::PLACEHOLDER) {
                                    *reference = terms::ArgRef::Entity(granting);
                                }
                            };
                            let mut effect_stack = vec![&mut triggered.effect];
                            let mut kind_stack: Vec<&mut terms::EffectKind> = Vec::new();
                            while let Some(effect) = effect_stack.pop() {
                                if let Some(object) = &mut effect.object {
                                    bind(object);
                                }
                                if let Some(terms::Subject::One(reference)) = &mut effect.affected {
                                    bind(reference);
                                }
                                kind_stack.push(&mut effect.kind);
                                for follow_up in effect.follow_ups.iter_mut().flatten() {
                                    kind_stack.push(follow_up);
                                }
                                if let Some(then) = &mut effect.then {
                                    effect_stack.push(then);
                                }
                                while let Some(kind) = kind_stack.pop() {
                                    match kind {
                                        terms::EffectKind::LinkObjects { to, .. } => bind(to),
                                        terms::EffectKind::Pair { partner } => bind(partner),
                                        terms::EffectKind::MoveCounters { from, .. } => bind(from),
                                        terms::EffectKind::SacrificeObjects(reference)
                                        | terms::EffectKind::ExileObjects(reference) => {
                                            bind(reference);
                                        }
                                        terms::EffectKind::CreateCopyTokens { source, .. } => {
                                            bind(source);
                                        }
                                        terms::EffectKind::BecomeAttacking { objects, player } => {
                                            bind(objects);
                                            bind(player);
                                        }
                                        terms::EffectKind::MayOrElse { then, otherwise } => {
                                            effect_stack.push(then);
                                            effect_stack.push(otherwise);
                                        }
                                        terms::EffectKind::Conditional {
                                            then, otherwise, ..
                                        } => {
                                            kind_stack.push(then);
                                            kind_stack.push(otherwise);
                                        }
                                        terms::EffectKind::ForEachPlayers { effect, .. }
                                        | terms::EffectKind::ForEachObjects { effect, .. } => {
                                            effect_stack.push(effect);
                                        }
                                        _ => {}
                                    }
                                }
                            }
                            logic::Ability::from(triggered)
                        }
                        other => other.clone(),
                    };
                    characteristics = characteristics.with_ability(&ability);
                }
            }
            _ => {
                characteristics = characteristics.with_layered(modification);
            }
        }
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
        let spell = cards::instant("Murder", cards::Mana::default());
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
