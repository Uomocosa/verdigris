use crate::cards;
use crate::events;
use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn copied_definition<E: Event>(
    _performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    source: &terms::ArgRef,
    colors: Option<&Vec<terms::Color>>,
    additional_subtypes: &[terms::SubtypeId],
    power_toughness: Option<&terms::PowerToughness>,
    no_mana_cost: bool,
    keyword_grants: &[logic::Keyword],
) -> Option<logic::CardDefinition> {
    let source_entity =
        if *source == terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY) {
            Some(context.source)
        } else {
            match context.answers.resolve(*source, context.event) {
                Some(rules::ArgValue::Entity(entity)) => Some(entity),
                Some(rules::ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
                _ => None,
            }
        };
    let source_is_resolving_spell = source_entity.is_some_and(|entity| {
        entity == context.source
            && context.answers.definitions.get(entity).is_ok_and(|definition| {
                definition.type_line.types.iter().any(|card_type| {
                    matches!(
                        card_type,
                        terms::CardType::Instant | terms::CardType::Sorcery
                    )
                })
            })
    });
    let source_entity = match (source_is_resolving_spell, context.battlefield_target) {
        (true, Some(target)) => Some(target),
        _ => source_entity,
    };
    let Some(mut definition) =
        source_entity.and_then(|entity| context.answers.definitions.get(entity).ok().cloned())
    else {
        bevy::log::debug!(
            target: "verdigris::111.12",
            "a copy token was not created because the copied object no longer exists"
        );
        return None;
    };
    if definition.type_line.types.contains(&terms::CardType::Instant)
        || definition.type_line.types.contains(&terms::CardType::Sorcery)
    {
        bevy::log::debug!(
            target: "verdigris::111.5",
            "a copy token was not created because the copied card is an instant or sorcery"
        );
        return None;
    }
    if let Some(face_down) = source_entity.and_then(|entity| {
        context
            .answers
            .entities
            .get(entity)
            .ok()
            .and_then(|found| found.get::<cards::FaceDown>().cloned())
    }) {
        let listed = &face_down.listed;
        definition = logic::CardDefinition::Single(logic::CardFace {
            name: String::new().into(),
            cost: logic::Mana::default(),
            stated_colors: listed.colors.clone(),
            type_line: logic::TypeLine {
                supertypes: Vec::new(),
                types: listed.listed_types(),
                subtypes: listed.subtypes.clone(),
            },
            power_toughness: Some(listed.listed_pt()),
            loyalty: None,
            lit_up: Vec::new(),
            text: listed.keywords.iter().cloned().map(logic::Ability::from).collect(),
            added_keywords: Vec::new(),
        });
    }
    if let Some(prototyped) = source_entity.and_then(|entity| {
        context
            .answers
            .entities
            .get(entity)
            .ok()
            .and_then(|found| found.get::<cards::Prototyped>().copied())
    }) {
        bevy::log::trace!(
            target: "verdigris::718.3d",
            ?source_entity,
            "copy of a permanent that was a prototyped spell: only its alternative characteristics"
        );
        let form = terms::CastForm::Prototype(*prototyped);
        definition = form.considered_definition(&definition).into_owned();
    }
    if no_mana_cost {
        definition.cost = logic::Mana::default();
    }
    if let Some(colors) = colors {
        definition.stated_colors.clone_from(colors);
    }
    for subtype in additional_subtypes {
        if !definition.type_line.subtypes.contains(subtype) {
            definition.type_line.subtypes.push(*subtype);
        }
    }
    definition.power_toughness = power_toughness.copied().or(definition.power_toughness);
    definition.added_keywords.extend(keyword_grants.iter().cloned());
    Some(definition)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::keywords;
    use magic_vocabulary::logic;
    use magic_vocabulary::terms;

    use super::copied_definition;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([SIGILED_SENTINEL]), P2]);
        let [sentinel] = game
            .player(p1)
            .cards_in(magic_vocabulary::BATTLEFIELD)
            .exactly::<1>(SIGILED_SENTINEL)
            .unwrap();
        let player = p1.id;
        let event = events::Draw {
            drawn: Vec::new(),
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let copied = copied_definition(
                    &rules::EffectPerformer,
                    &context,
                    &terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY),
                    None,
                    &[],
                    None,
                    true,
                    &[],
                );
                assert!(copied.is_none());
            })
            .unwrap();
        let event = events::Draw {
            drawn: Vec::new(),
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let copied = copied_definition(
                    &rules::EffectPerformer,
                    &context,
                    &terms::ArgRef::Entity(*sentinel),
                    None,
                    &[],
                    None,
                    false,
                    &[keywords::flying()],
                )
                .expect("Sigiled Sentinel is on the battlefield");
                assert_eq!(
                    copied.text.len(),
                    2,
                    "702.165c: a keyword gained by a copy effect is not part of the copied text"
                );
                let copied_keywords: Vec<_> = copied.keywords().collect();
                assert_eq!(
                    copied_keywords.len(),
                    3,
                    "707.2: the copy still has the gained keyword, apart from its text"
                );
                let backup = copied_keywords
                    .iter()
                    .find(|keyword| keyword.id == keywords::backup(1).id)
                    .expect("the copy keeps its printed backup");
                let terms::Modification::Triggered(trigger) =
                    backup.abilities().into_iter().next().expect("backup's trigger")
                else {
                    panic!("backup's only modification is its triggered ability");
                };
                let Some(terms::EffectKind::Conditional { ref then, .. }) =
                    trigger.effect.follow_ups[0]
                else {
                    panic!("702.165a: the gain is conditional on the chosen creature being another creature");
                };
                assert_eq!(
                    **then,
                    terms::EffectKind::ApplyModification(terms::Modification::Characteristic(
                        terms::Layered::GainAbilities(vec![logic::Ability::from(
                            keywords::vigilance(),
                        )]),
                    )),
                    "702.165c: the copy's backup grants vigilance printed below it, not the flying gained by the copy effect"
                );
            })
            .unwrap();
    }
}
