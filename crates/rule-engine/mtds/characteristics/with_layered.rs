use crate::cards;
use crate::effects;

pub fn with_layered(
    mut characteristics: cards::Characteristics,
    modification: &effects::Layered,
) -> cards::Characteristics {
    match modification {
        effects::Layered::BecomeColor(colors) => characteristics.colors.clone_from(colors),
        effects::Layered::BecomeEveryCreatureType => {
            characteristics.subtypes.is_every_creature_type = true;
        }
        effects::Layered::GainKeyword(keyword) => {
            if !keyword.is_redundant() || !characteristics.keywords.contains(keyword) {
                characteristics.keywords.push(keyword.clone());
            }
        }
        effects::Layered::LoseKeyword(keyword) => {
            characteristics.keywords.retain(|kept| kept != keyword);
        }
        effects::Layered::GainAbilities(abilities) => {
            for ability in abilities {
                characteristics = characteristics.with_ability(ability);
            }
        }
        effects::Layered::GainAbilitiesPrintedBelow => {}
        effects::Layered::LoseTypes(lost) => {
            characteristics.types.retain(|held| !lost.contains(held));
            if lost.contains(&cards::CardType::Creature) {
                characteristics
                    .subtypes
                    .listed
                    .retain(|subtype| !magic_vocabulary::CREATURE_TYPES.contains(subtype));
                characteristics.subtypes.is_every_creature_type = false;
            }
        }
        effects::Layered::GainControl(player) => characteristics.controller = Some(*player),
        effects::Layered::BecomeTypes {
            supertypes,
            types,
            subtypes,
            retention,
        } => {
            if *retention == magic_vocabulary::terms::BecomeTypesRetention::ReplaceCreatureSubtypes
            {
                characteristics
                    .subtypes
                    .listed
                    .retain(|subtype| !magic_vocabulary::CREATURE_TYPES.contains(subtype));
                characteristics.subtypes.is_every_creature_type = false;
            }
            for supertype in supertypes {
                if !characteristics.supertypes.contains(supertype) {
                    characteristics.supertypes.push(*supertype);
                }
            }
            for card_type in types {
                if !characteristics.types.contains(card_type) {
                    characteristics.types.push(*card_type);
                }
            }
            for subtype in subtypes {
                if !characteristics.subtypes.listed.contains(subtype) {
                    characteristics.subtypes.listed.push(*subtype);
                }
            }
        }
        effects::Layered::SetPowerToughness { power, toughness } => {
            characteristics.power_toughness = Some(cards::PowerToughness {
                power: *power,
                toughness: *toughness,
            });
        }
        effects::Layered::ModifyPT { power, toughness } => {
            characteristics.power_toughness =
                characteristics.power_toughness.map(|base| cards::PowerToughness {
                    power: base.power.saturating_add(*power),
                    toughness: base.toughness.saturating_add(*toughness),
                });
        }
    }
    characteristics
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::cost;
    use crate::effects;
    use crate::keywords;
    use crate::players;
    use crate::pt;
    use crate::testing;

    use super::with_layered;

    #[test]
    fn test_usage() {
        let bears = (testing::GRIZZLY_BEARS.definition)();
        let characteristics = cards::Characteristics::from_printed(&bears, true);
        let recoloured = with_layered(
            characteristics.clone(),
            &effects::Layered::BecomeColor(vec![cards::Color::Blue]),
        );
        assert_eq!(recoloured.colors, vec![cards::Color::Blue]);
        assert_eq!(recoloured.power_toughness, Some(pt!(2, 2)));
        let controller = players::PlayerId(bevy::prelude::Entity::PLACEHOLDER);
        let stolen = with_layered(recoloured, &effects::Layered::GainControl(controller));
        assert_eq!(stolen.controller, Some(controller));
        assert!(
            with_layered(
                characteristics.clone(),
                &effects::Layered::BecomeEveryCreatureType
            )
            .subtypes
            .is_every_creature_type
        );
        let retained = with_layered(
            characteristics.clone(),
            &effects::Layered::BecomeTypes {
                supertypes: vec![cards::Supertype::Legendary],
                types: vec![cards::CardType::Artifact, cards::CardType::Creature],
                subtypes: Vec::new(),
                retention: magic_vocabulary::terms::BecomeTypesRetention::RetainAll,
            },
        );
        assert_eq!(
            retained.types,
            vec![cards::CardType::Creature, cards::CardType::Artifact]
        );
        assert!(retained.subtypes.contains(magic_vocabulary::BEAR));
        assert!(
            retained.supertypes.contains(&cards::Supertype::Legendary),
            "205.1: a becomes effect can grant a supertype"
        );
        let replaced = with_layered(
            characteristics.clone(),
            &effects::Layered::BecomeTypes {
                supertypes: Vec::new(),
                types: vec![cards::CardType::Creature],
                subtypes: vec![magic_vocabulary::prelude::ELEMENTAL],
                retention: magic_vocabulary::terms::BecomeTypesRetention::ReplaceCreatureSubtypes,
            },
        );
        assert!(!replaced.subtypes.contains(magic_vocabulary::BEAR));
        assert!(replaced.subtypes.contains(magic_vocabulary::prelude::ELEMENTAL));
        let based = with_layered(
            characteristics,
            &effects::Layered::SetPowerToughness {
                power: 0,
                toughness: 0,
            },
        );
        assert_eq!(based.power_toughness, Some(pt!(0, 0)));
        let bears = (testing::GRIZZLY_BEARS.definition)();
        let characteristics = cards::Characteristics::from_printed(&bears, true);
        let gained_flying = with_layered(
            characteristics.clone(),
            &effects::Layered::GainAbilities(vec![magic_vocabulary::logic::Ability::from(
                keywords::flying(),
            )]),
        );
        assert_eq!(gained_flying.keywords, vec![keywords::flying()], "613.1f");
        let warden = (testing::SOUL_WARDEN.definition)();
        let gained_trigger = warden.triggered_abilities().next().unwrap();
        let gained_triggered = with_layered(
            characteristics,
            &effects::Layered::GainAbilities(vec![magic_vocabulary::logic::Ability::from(
                gained_trigger.clone(),
            )]),
        );
        assert_eq!(
            gained_triggered.triggered_abilities,
            vec![gained_trigger],
            "613.1f"
        );
    }

    #[test]
    fn gaining_counting_keyword_twice_counts_twice() {
        use magic_vocabulary::keywords;
        let counting = [
            ("702.108b prowess", keywords::prowess()),
            ("702.23c rampage", keywords::rampage(1)),
            (
                "702.24b cumulative upkeep",
                keywords::cumulative_upkeep(cost![1]),
            ),
            ("702.25b flanking", keywords::flanking()),
            ("702.39b provoke", keywords::provoke()),
            ("702.40b storm", keywords::storm()),
            ("702.45b bushido", keywords::bushido(1)),
            ("702.46b soulshift", keywords::soulshift(1)),
            ("702.60b ripple", keywords::ripple(1)),
            ("702.68b frenzy", keywords::frenzy(1)),
            ("702.69b gravestorm", keywords::gravestorm()),
            ("702.70b poisonous", keywords::poisonous(1)),
            ("702.85c cascade", keywords::cascade()),
            ("702.86b annihilator", keywords::annihilator(1)),
            ("702.91b battle cry", keywords::battle_cry()),
            ("702.100d evolve", keywords::evolve()),
            ("702.101b extort", keywords::extort()),
            ("702.105b dethrone", keywords::dethrone()),
            ("702.112c renown", keywords::renown(1)),
            ("702.115b ingest", keywords::ingest()),
            ("702.116b myriad", keywords::myriad()),
            ("702.121b melee", keywords::melee()),
            ("702.123b fabricate", keywords::fabricate(1)),
            ("702.130b afflict", keywords::afflict(1)),
            ("702.134b mentor", keywords::mentor()),
            ("702.135b afterlife", keywords::afterlife(1)),
            ("702.149b training", keywords::training()),
        ];
        let bears = (testing::GRIZZLY_BEARS.definition)();
        for (name, keyword) in counting {
            let characteristics = cards::Characteristics::from_printed(&bears, true);
            let once = with_layered(
                characteristics,
                &effects::Layered::GainKeyword(keyword.clone()),
            );
            let twice = with_layered(once, &effects::Layered::GainKeyword(keyword));
            assert_eq!(
                twice.with_keyword_abilities().triggered_abilities.len(),
                2,
                "{name}: each instance triggers separately"
            );
        }
    }

    #[test]
    fn gaining_affinity_twice_counts_twice() {
        use magic_vocabulary::keywords;
        let bears = (testing::GRIZZLY_BEARS.definition)();
        let characteristics = cards::Characteristics::from_printed(&bears, true);
        let affinity = keywords::affinity_for(magic_vocabulary::card_text::artifact());
        let once = with_layered(
            characteristics,
            &effects::Layered::GainKeyword(affinity.clone()),
        );
        let twice = with_layered(once, &effects::Layered::GainKeyword(affinity));
        assert_eq!(
            twice.keywords.len(),
            2,
            "702.41b: each instance of affinity applies"
        );
    }

    #[test]
    fn gaining_enters_with_keyword_twice_keeps_both_instances() {
        use magic_vocabulary::keywords;
        let enters_with = [
            ("702.38b amplify", keywords::amplify(1)),
            ("702.44d sunburst", keywords::sunburst()),
            ("702.54c bloodthirst", keywords::bloodthirst(1)),
        ];
        let bears = (testing::GRIZZLY_BEARS.definition)();
        for (name, keyword) in enters_with {
            let characteristics = cards::Characteristics::from_printed(&bears, true);
            let once = with_layered(
                characteristics,
                &effects::Layered::GainKeyword(keyword.clone()),
            );
            let twice = with_layered(once, &effects::Layered::GainKeyword(keyword));
            assert_eq!(
                twice.keywords.len(),
                2,
                "{name}: each instance applies separately"
            );
        }
    }

    #[test]
    fn gaining_unmarked_keyword_twice_keeps_both_copies() {
        use magic_vocabulary::keywords;
        let separate = [
            ("702.63c vanishing", keywords::vanishing(1)),
            ("702.43b modular", keywords::modular(1)),
            ("702.58b graft", keywords::graft(1)),
            ("702.64c absorb", keywords::absorb(1)),
        ];
        let bears = (testing::GRIZZLY_BEARS.definition)();
        for (name, keyword) in separate {
            let characteristics = cards::Characteristics::from_printed(&bears, true);
            let once = with_layered(
                characteristics,
                &effects::Layered::GainKeyword(keyword.clone()),
            );
            let twice = with_layered(once, &effects::Layered::GainKeyword(keyword));
            assert_eq!(
                twice.keywords.len(),
                2,
                "{name}: each instance works separately (113.2c)"
            );
        }
    }

    #[test]
    fn gaining_redundant_keyword_twice_keeps_one() {
        use magic_vocabulary::keywords;
        let redundant = [
            ("702.9c flying", keywords::flying()),
            ("702.2f deathtouch", keywords::deathtouch()),
            ("702.15f lifelink", keywords::lifelink()),
            ("702.80d wither", keywords::wither()),
        ];
        let bears = (testing::GRIZZLY_BEARS.definition)();
        for (name, keyword) in redundant {
            let characteristics = cards::Characteristics::from_printed(&bears, true);
            let once = with_layered(
                characteristics,
                &effects::Layered::GainKeyword(keyword.clone()),
            );
            let twice = with_layered(once, &effects::Layered::GainKeyword(keyword));
            assert_eq!(
                twice.keywords.len(),
                1,
                "{name}: multiple instances are redundant"
            );
        }
    }
}
