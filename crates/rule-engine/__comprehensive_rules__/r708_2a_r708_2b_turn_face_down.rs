use bevy::prelude::{Commands, MessageReader, MessageWriter, Query, Without};

use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;

/// 708.2a If a face-up permanent is turned face down by a spell or ability that doesn’t list any
/// characteristics for that object, it becomes a 2/2 face-down creature with no text, no name, no
/// subtypes, and no mana cost. A permanent that enters the battlefield face down also has these
/// characteristics unless otherwise specified by the effect that put it onto the battlefield face
/// down or allowed it to be cast face down. These values are the copiable values of that object’s
/// characteristics.
///
/// 708.2b A face-down permanent can’t be turned face-down. If a spell or ability attempts to turn
/// a face-down permanent face down, nothing happens and that effect doesn’t change any of its
/// characteristics or their copiable values.
///
/// # Notes
///
/// 708.2 ("Face-down spells and face-down permanents have no characteristics other than those
/// listed by the ability or rules that allowed the spell or permanent to be face down.") is
/// performed by the layer 1b step in `crates/rule-engine/mtds/characteristics/with_face_down.rs`
/// (613.2b), not here: this system only changes the face-up/face-down status (110.5). A permanent
/// entering the battlefield face down (708.3, 708.4) is a later job, as is turning one face up
/// (708.8). The layer 1b step clears every printed ability list from the derived characteristics
/// (708.2 "no text": triggered, activated, continuous, replacement and the spell ability), so a
/// reader asking `Rules::characteristics` sees none of them; effects in later layers and the
/// listed keywords' abilities, expanded after 1b, still apply on top of the face-down values.
/// Keyword counters are not modelled in that step or in `with_counters`: 122.1b ("A keyword
/// counter on a permanent or on a card in a zone other than the battlefield causes that object
/// to gain that keyword.") and 613.1f ("Layer 6: Ability-adding effects, keyword counters,
/// ability-removing effects, and effects that say an object can’t have an ability are applied.")
/// would let a face-down (or face-up) permanent gain a keyword from a counter; only +1/+1 and
/// -1/-1 counters affect the derived characteristics today. 613.7f ("A permanent receives a new
/// timestamp each time it turns face up or face down.") has no separate timestamp here: 1b is the
/// base the later layers apply on top of, whatever the timestamps of the effects already on the
/// permanent. The name, supertypes and mana value are `Characteristics` fields the 1b step clears,
/// so their readers ask `Rules::characteristics` (or the `eval_*` over it) rather than the printed
/// definition; the last-known snapshot frozen when a permanent leaves carries the same cleared
/// values, so look-back questions about a permanent that died face down still see mana value 0. A
/// copy of a face-down permanent takes the listed values as its copiable values and is
/// itself face up (`copied_definition.rs`, 707.2/707.3); a face-down permanent becoming a copy
/// (708.10) has no permanent-copy effect to perform it with today.
pub fn r708_2a_r708_2b_turn_face_down(
    mut turns: MessageReader<Resolve<events::TurnFaceDown>>,
    mut did_turns: MessageWriter<Did<events::TurnFaceDown>>,
    mut commands: Commands,
    face_up: Query<(), Without<cards::FaceDown>>,
    phased_out: Query<(), bevy::prelude::With<cards::PhasedOut>>,
) {
    for turn in turns.read() {
        bevy::log::trace!(
            target: "verdigris::708.2a",
            permanent = ?turn.permanent,
            characteristics = ?turn.characteristics,
            cause = ?turn.cause,
            "turns face down"
        );
        if face_up.get(turn.permanent).is_err() {
            bevy::log::trace!(
                target: "verdigris::708.2b",
                permanent = ?turn.permanent,
                "already face down: nothing happens"
            );
            continue;
        }
        if phased_out.get(turn.permanent).is_ok() {
            bevy::log::trace!(
                target: "verdigris::702.26b",
                permanent = ?turn.permanent,
                "phased out: treated as though it does not exist"
            );
            continue;
        }
        commands.entity(turn.permanent).insert(cards::FaceDown::new(turn.characteristics.clone()));
        did_turns.write(Did((**turn).clone()));
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::cards;
    use crate::counters;
    use crate::datalog;
    use crate::events;
    use crate::keywords;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::zones;
    use frogmyr::{Facts, Value};
    use magic_vocabulary::CYBERMAN;
    use magic_vocabulary::THIS;
    use magic_vocabulary::card_text;

    #[test]
    fn cyber_conversion_turns_a_creature_face_down() -> TestResult {
        fn has_mana_value(game: &mut MockGame, card: bevy::prelude::Entity, value: i64) -> bool {
            let mut found = false;
            let _ = game.read_rules(|answers, _legal| {
                let mut facts = Facts::default();
                datalog::Solver::entity_facts(&answers.rules, &mut facts, card);
                found = facts.contains(
                    &datalog::Solver::CHARACTERISTIC,
                    &[
                        Value::Entity(card.to_bits()),
                        Value::Sym("ManaValue"),
                        Value::Int(value),
                    ],
                );
            });
            found
        }

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE])
                .hand([CYBER_CONVERSION, CYBER_CONVERSION])
                .mana_pool(mana![U, U, U, U]),
            P2.battlefield_tapped([GRIZZLY_BEARS]),
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [conversion_1, conversion_2] =
            game.player(p1).cards_in(HAND).exactly::<2>(CYBER_CONVERSION)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let before = answers.characteristics(*drake, false);
                assert!(
                    before.keywords.iter().any(|keyword| keyword.id == keywords::FLYING),
                    "flying before"
                );
                assert_eq!(before.colors, vec![cards::Color::Blue], "blue before");
            })
            .unwrap();

        game.play([
            p1.cast(conversion_1).targeting(drake).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(conversion_2).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.has::<cards::FaceDown>(drake), "708.2a status");
        assert!(game.has::<cards::FaceDown>(bears), "708.2a status");
        assert!(game.is_tapped(bears), "same object: still tapped");
        assert_eq!(game.pt(drake), Some(crate::pt!(2, 2)), "708.2a base 2/2");
        assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)), "708.2a base 2/2");
        assert_eq!(
            game.get::<cards::EffectiveColors>(drake).map(|colors| colors.to_vec()),
            Some(Vec::new()),
            "708.2: no colour listed"
        );
        assert!(
            game.get::<cards::EffectiveSubtypes>(bears)
                .is_some_and(|subtypes| subtypes.contains(CYBERMAN)
                    && !subtypes.contains(magic_vocabulary::BEAR)),
            "708.2: Cyberman, not Bear"
        );
        assert!(has_mana_value(&mut game, *drake, 0), "708.2a: no mana cost");
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let drake_now = answers.characteristics(*drake, false);
                assert!(
                    drake_now.types.contains(&cards::CardType::Creature)
                        && drake_now.types.contains(&cards::CardType::Artifact),
                    "Cyber Conversion: artifact creature, got {:?}",
                    drake_now.types
                );
                assert!(drake_now.keywords.is_empty(), "708.2: no text, flying gone");
                assert!(drake_now.triggered_abilities.is_empty(), "708.2: no text");
                let bears_now = answers.characteristics(*bears, false);
                assert_eq!(bears_now.subtypes.listed, vec![CYBERMAN]);
            })
            .unwrap();

        Ok(())
    }

    #[test]
    fn counters_and_pumps_apply_on_top_of_a_face_down_permanent() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE])
                .hand([CYBER_CONVERSION, BATTLEGROWTH, GIANT_GROWTH])
                .mana_pool(mana![U, U, G, G]),
            P2,
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        let [conversion] = game.player(p1).cards_in(HAND).exactly::<1>(CYBER_CONVERSION)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(BATTLEGROWTH)?;
        let [giant] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        game.play([
            p1.cast(growth).targeting(drake).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.pt(drake), Some(crate::pt!(3, 3)), "counter before");
        game.play([
            p1.cast(conversion).targeting(drake).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.has::<cards::FaceDown>(drake), "708.2a status");
        assert_eq!(
            game.get::<counters::Counters>(drake).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1),
            "same object: counters stay"
        );
        assert_eq!(
            game.pt(drake),
            Some(crate::pt!(3, 3)),
            "708.2a base 2/2 + counter"
        );
        game.play([
            p1.cast(giant).targeting(drake).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert_eq!(game.pt(drake), Some(crate::pt!(6, 6)), "pump on top of 1b");
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.pt(drake),
            Some(crate::pt!(3, 3)),
            "pump ends, counter stays"
        );
        Ok(())
    }

    #[test]
    fn a_face_down_permanent_cant_be_turned_face_down_again() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CYBER_CONVERSION, CYBER_CONVERSION]).mana_pool(mana![U, U, U, U]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [conversion_1, conversion_2] =
            game.player(p1).cards_in(HAND).exactly::<2>(CYBER_CONVERSION)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(conversion_1).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        let turn_downs = |game: &MockGame| {
            game.did_rows::<events::TurnFaceDown>()
                .iter()
                .filter(|row| row.arg == *events::TurnFaceDown::PERMANENT)
                .count()
        };
        assert_eq!(turn_downs(&game), 1, "first turn-down");
        game.play([
            p1.cast(conversion_2).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            turn_downs(&game),
            1,
            "708.2b: nothing happens the second time"
        );
        assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
        assert!(
            game.get::<cards::EffectiveSubtypes>(bears)
                .is_some_and(|subtypes| subtypes.contains(CYBERMAN)),
            "708.2b: characteristics unchanged"
        );
        Ok(())
    }

    #[test]
    fn a_face_down_permanent_that_dies_is_the_printed_card_in_the_graveyard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CYBER_CONVERSION, MURDER]).mana_pool(mana![U, U, 1, B, B]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [conversion] = game.player(p1).cards_in(HAND).exactly::<1>(CYBER_CONVERSION)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(conversion).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.has::<cards::FaceDown>(bears));
        let mana_value_amount = |world: &mut bevy::ecs::world::World| {
            world
                .run_system_once(move |answers: rules::Rules| {
                    let event = events::AbilityContext {
                        spell_or_ability: *bears,
                    };
                    rules::Rules::characteristic_amount(
                        &answers,
                        card_text::mana_value().of(THIS),
                        &event,
                        *bears,
                    )
                })
                .unwrap()
        };
        assert_eq!(
            mana_value_amount(game.app.world_mut()),
            0,
            "708.2a: no mana cost"
        );
        game.play([
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            mana_value_amount(game.app.world_mut()),
            0,
            "708.2a look-back: mana value of a permanent that died face down"
        );
        assert!(
            game.moved(bears).to(GRAVEYARD).of(p2),
            "400.7: a new object"
        );
        let [dead_bears] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(
            !game.has::<cards::FaceDown>(dead_bears),
            "400.7: face up in the graveyard"
        );
        let definition = game.get::<cards::CardDefinition>(dead_bears).unwrap();
        assert_eq!(*definition.name, "Grizzly Bears");
        assert!(definition.type_line.subtypes.contains(&magic_vocabulary::BEAR));
        assert_eq!(definition.type_line.types, vec![cards::CardType::Creature]);
        Ok(())
    }

    #[test]
    fn a_copy_of_a_face_down_permanent_is_face_up_with_the_face_down_values() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS])
                .hand([CYBER_CONVERSION, REPLICATION_TECHNIQUE])
                .mana_pool(mana![U, U, 4, U]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [conversion] = game.player(p1).cards_in(HAND).exactly::<1>(CYBER_CONVERSION)?;
        let [technique] = game.player(p1).cards_in(HAND).exactly::<1>(REPLICATION_TECHNIQUE)?;
        game.play([
            p1.cast(conversion).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(technique).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.decline()])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        assert!(
            game.has::<cards::FaceDown>(bears),
            "the original stays face down"
        );
        let battlefield_zone = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let permanents: Vec<(bevy::prelude::Entity, cards::CardDefinition)> =
            game.with_query::<(
                bevy::prelude::Entity,
                &cards::CardDefinition,
                &zones::InZone,
            ), Vec<(bevy::prelude::Entity, cards::CardDefinition)>>(|found| {
                found
                    .iter()
                    .filter(|(_, _, zone)| ***zone == battlefield_zone)
                    .map(|(entity, definition, _)| (entity, (*definition).clone()))
                    .collect()
            });
        assert_eq!(permanents.len(), 2, "707.2: the copy is a token permanent");
        let (copy_entity, copy) = permanents
            .iter()
            .find(|(_, definition)| definition.type_line.subtypes.contains(&CYBERMAN))
            .expect("a Cyberman copy");
        assert!(
            !game.has::<cards::FaceDown>(*copy_entity),
            "707.3: the copy is face up"
        );
        assert!(
            copy.name.is_empty(),
            "707.2: no name is listed, so the copy has none"
        );
        assert_eq!(copy.type_line.types.len(), 2, "707.2 copiable types");
        assert!(copy.type_line.types.contains(&cards::CardType::Artifact));
        assert!(copy.type_line.types.contains(&cards::CardType::Creature));
        assert_eq!(
            copy.power_toughness,
            Some(crate::pt!(2, 2)),
            "707.2 copiable P/T"
        );
        assert!(
            copy.stated_colors.is_empty() && copy.cost.mana_value() == 0,
            "707.2 copiable values"
        );
        Ok(())
    }

    #[test]
    fn a_face_down_creature_exiled_by_changeling_hero_returns_face_up() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE])
                .hand([CYBER_CONVERSION, CHANGELING_HERO])
                .mana_pool(mana![U, U, 4, W]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        let [conversion] = game.player(p1).cards_in(HAND).exactly::<1>(CYBER_CONVERSION)?;
        let [hero_card] = game.player(p1).cards_in(HAND).exactly::<1>(CHANGELING_HERO)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p1.cast(conversion).targeting(drake).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.has::<cards::FaceDown>(drake),
            "face down before the Hero"
        );
        game.play([p1.cast(hero_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        assert!(game.moved(drake).to(crate::EXILE).of(p1));
        let [hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CHANGELING_HERO)?;
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(hero).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(hero).to(GRAVEYARD).of(p1));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [returned] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        assert!(
            !game.has::<cards::FaceDown>(*returned),
            "400.7: a new object on return — face up, not face down"
        );
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let back = answers.characteristics(*returned, false);
                assert_eq!(&*back.name, "Wind Drake", "400.7: the printed card again");
                assert!(
                    back.keywords.iter().any(|keyword| keyword.id == keywords::FLYING),
                    "400.7: flying is back face up, got {:?}",
                    back.keywords
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_phased_out_face_down_permanent_phases_in_face_down() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CYBER_CONVERSION, REALITY_RIPPLE, TIME_AND_TIDE])
                .mana_pool(mana![U, U, 1, U, U, U, U]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [conversion] = game.player(p1).cards_in(HAND).exactly::<1>(CYBER_CONVERSION)?;
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [tide] = game.player(p1).cards_in(HAND).exactly::<1>(TIME_AND_TIDE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(conversion).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(ripple).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.has::<cards::PhasedOut>(bears), "702.26b status");
        assert!(
            game.has::<cards::FaceDown>(bears),
            "110.5c: status retained while phased out"
        );
        game.play([p1.cast(tide).pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert!(!game.has::<cards::PhasedOut>(bears), "702.26c status");
        assert!(game.has::<cards::FaceDown>(bears), "phases in face down");
        assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
        Ok(())
    }
}
