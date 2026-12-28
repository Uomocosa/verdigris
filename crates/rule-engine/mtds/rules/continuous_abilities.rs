use bevy::prelude::Entity;

use crate::abilities;
use crate::cards;
use crate::effects;
use crate::rules;

#[must_use]
pub fn continuous_abilities(answers: &rules::Rules, entity: Entity) -> Vec<abilities::Continuous> {
    let Some(definition) = answers.definitions.get(entity).ok() else {
        return answers.characteristics(entity, false).continuous_abilities;
    };
    let face_down =
        answers.entities.get(entity).is_ok_and(|found| found.get::<cards::FaceDown>().is_some());
    let changed_by_an_effect = answers.effects.iter().any(|effect| {
        effect.affected == entity
            && matches!(
                effect.modification,
                effects::Modification::Characteristic(_)
            )
    });
    if face_down || changed_by_an_effect {
        return answers.characteristics(entity, false).continuous_abilities;
    }
    let printed: &vocabulary::logic::CardDefinition = definition;
    let considered = if printed.is_split() {
        let form = answers
            .entities
            .get(entity)
            .ok()
            .and_then(|found| found.get::<cards::Prototyped>())
            .copied()
            .map(|prototyped| vocabulary::terms::CastForm::Prototype(*prototyped))
            .or_else(|| {
                answers
                    .entities
                    .get(entity)
                    .ok()
                    .and_then(|found| found.get::<cards::Bestowed>())
                    .copied()
                    .map(|bestowed| vocabulary::terms::CastForm::Bestowed(*bestowed))
            })
            .or_else(|| {
                answers
                    .entities
                    .get(entity)
                    .ok()
                    .and_then(|found| found.get::<cards::SplitCast>())
                    .copied()
                    .map(|split| *split)
            })
            .unwrap_or_else(|| {
                if answers.is_on_stack(entity) {
                    answers.announced_form(entity)
                } else {
                    vocabulary::terms::CastForm::Normal
                }
            });
        form.considered_definition(printed)
    } else {
        std::borrow::Cow::Borrowed(printed)
    };
    let mut result: Vec<abilities::Continuous> =
        considered.continuous_abilities().cloned().collect();
    let mut instances: std::collections::HashMap<vocabulary::terms::KeywordId, u32> =
        std::collections::HashMap::new();
    for keyword in considered.keywords() {
        let instance = instances.entry(keyword.id).or_insert(0);
        let current = *instance;
        *instance = current.saturating_add(1);
        for modification in keyword.abilities_with_instance(current) {
            match modification {
                effects::Modification::Continuous(continuous) => result.push(*continuous),
                effects::Modification::Characteristic(_) => {
                    return answers.characteristics(entity, false).continuous_abilities;
                }
                _ => {}
            }
        }
    }
    abilities::PairNumbering::default().number_replacement_pairs(&mut result);
    result
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [_p1, _p2]) = MockGame::new([P1.hand(ALL_CARDS.iter().copied()), P2]);
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let mut seen: Vec<cards::CardDefinition> = Vec::new();
                let mut count = 0;
                for (entity, definition, in_zone) in answers.static_sources.iter() {
                    if !answers.zones.contains(vocabulary::terms::ZoneName::Hand, **in_zone) {
                        continue;
                    }
                    count += 1;
                    seen.push(definition.clone());
                    assert_eq!(
                        answers.continuous_abilities(entity),
                        answers.characteristics(entity, false).continuous_abilities,
                        "{}: shortcut differs from characteristics",
                        *definition.name
                    );
                }
                assert_eq!(count, ALL_CARDS.len(), "every ALL_CARDS card was in hand");
                let missing: Vec<String> = ALL_CARDS
                    .iter()
                    .filter(|card| !seen.contains(&cards::CardDefinition::from(**card)))
                    .map(|card| format!("{}", card.name))
                    .collect();
                assert!(
                    missing.is_empty(),
                    "ALL_CARDS definitions not in hand: {missing:?}"
                );
            })
            .unwrap();

        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([FELIDAR_SOVEREIGN]),
            P2.battlefield([TEST_NIGHT_OF_THE_HUNT]),
        ]);
        let [sovereign] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FELIDAR_SOVEREIGN)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    answers.continuous_abilities(*sovereign),
                    answers.characteristics(*sovereign, false).continuous_abilities,
                    "lost vigilance: shortcut differs from characteristics"
                );
            })
            .unwrap();

        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([ALWAYS_WATCHING, GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    answers.continuous_abilities(*bears),
                    answers.characteristics(*bears, false).continuous_abilities,
                    "gained vigilance: shortcut differs from characteristics"
                );
            })
            .unwrap();

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE]).hand([CYBER_CONVERSION]).mana_pool(mana![U, U, U, U]),
            P2,
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        let [conversion] = game.player(p1).cards_in(HAND).exactly::<1>(CYBER_CONVERSION)?;
        game.play([
            p1.cast(conversion).targeting(drake).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    answers.continuous_abilities(*drake),
                    answers.characteristics(*drake, false).continuous_abilities,
                    "face down: shortcut differs from characteristics"
                );
            })
            .unwrap();

        Ok(())
    }

    #[test]
    fn face_down_knight_has_no_continuous_abilities() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([KNIGHT_OF_GRACE]).hand([CYBER_CONVERSION]).mana_pool(mana![U, U, U, U]),
            P2,
        ]);
        let [knight] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KNIGHT_OF_GRACE)?;
        let [conversion] = game.player(p1).cards_in(HAND).exactly::<1>(CYBER_CONVERSION)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    !answers.characteristics(*knight, false).continuous_abilities.is_empty(),
                    "setup: knight printed continuous"
                );
            })
            .unwrap();
        game.play([
            p1.cast(conversion).targeting(knight).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers.characteristics(*knight, false).continuous_abilities.is_empty(),
                    "708.2: face-down knight has no continuous"
                );
                assert_eq!(
                    answers.continuous_abilities(*knight),
                    answers.characteristics(*knight, false).continuous_abilities,
                    "face-down static: shortcut differs from characteristics"
                );
            })
            .unwrap();
        Ok(())
    }
}
