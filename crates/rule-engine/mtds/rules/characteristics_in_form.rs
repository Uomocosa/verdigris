use bevy::prelude::Entity;

use crate::cards;
use crate::counters;
use crate::effects;
use crate::rules;
use crate::zones;

pub fn characteristics_in_form(
    answers: &rules::Rules,
    entity: Entity,
    look_back: bool,
    form: vocabulary::terms::CastForm,
) -> cards::Characteristics {
    if look_back
        && let Ok(found) = answers.entities.get(entity)
        && let Some(last_known) = found.get::<zones::LastKnown>()
    {
        bevy::log::trace!(
            target: "verdigris::608.2h",
            ?entity,
            look_back,
            "characteristics from last known"
        );
        let snapshot: &cards::Characteristics = last_known;
        return snapshot.clone();
    }
    let applicable: Vec<effects::ContinuousEffect> =
        answers.effects.iter().filter(|effect| effect.affected == entity).cloned().collect();
    let held =
        answers.entities.get(entity).ok().and_then(|found| found.get::<counters::Counters>());
    let entered_under = answers
        .entities
        .get(entity)
        .ok()
        .and_then(|found| found.get::<cards::EnteredUnder>())
        .map(|under| **under);
    let face_down =
        answers.entities.get(entity).ok().and_then(|found| found.get::<cards::FaceDown>());
    answers
        .definitions
        .get(entity)
        .map_or(
            cards::Characteristics {
                on_battlefield: true,
                name: String::new().into(),
                supertypes: Vec::new(),
                mana_value: 0,
                types: Vec::new(),
                subtypes: cards::Subtypes::EMPTY,
                colors: Vec::new(),
                power_toughness: None,
                loyalty: None,
                keywords: Vec::new(),
                triggered_abilities: Vec::new(),
                activated_abilities: Vec::new(),
                continuous_abilities: Vec::new(),
                replacement_abilities: Vec::new(),
                spell_ability: None,
                controller: None,
            },
            |definition| {
                cards::Characteristics::from_printed(&form.considered_definition(definition), true)
            },
        )
        .with_face_down(face_down)
        .with_effects(&applicable)
        .with_counters(held)
        .with_keyword_abilities()
        .with_default_controller(entered_under)
}

#[cfg(test)]
mod tests {
    use crate::rules;
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::keywords;
    use crate::testing::BONESPLITTER;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::HATEFLAYER;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;

    use super::characteristics_in_form;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, HATEFLAYER, BONESPLITTER]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let normal = characteristics_in_form(
                    &answers,
                    *bears,
                    false,
                    vocabulary::terms::CastForm::Normal,
                );
                assert_eq!(normal, answers.characteristics(*bears, false));
                assert!(!normal.keywords.contains(&keywords::vigilance()));
                assert_eq!(
                    answers.activated_abilities(*hateflayer),
                    (HATEFLAYER.definition)().ordered_activated_abilities()
                );
                assert_eq!(
                    answers.activated_abilities(*bonesplitter),
                    (BONESPLITTER.definition)().ordered_activated_abilities(),
                    "Bonesplitter's equip is the keyword ability in the list"
                );
                let alternative = characteristics_in_form(
                    &answers,
                    *bears,
                    false,
                    vocabulary::terms::CastForm::Alternative(vocabulary::terms::KeywordId(
                        "702.34a/flashback",
                    )),
                );
                assert_eq!(alternative.types, normal.types);
            })
            .unwrap();
        Ok(())
    }
}
