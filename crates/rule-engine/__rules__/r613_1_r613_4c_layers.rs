use bevy::prelude::{Commands, Entity, Query};

use crate::BATTLEFIELD;
use crate::cards;
use crate::counters;
use crate::effects;
use crate::zones;

/// 613.1. The values of an object’s characteristics are determined by starting with the actual
/// object. For a card, that means the values of the characteristics printed on that card. For a
/// token or a copy of a spell or card, that means the values of the characteristics defined by the
/// effect that created it. Then all applicable continuous effects are applied in a series of layers
/// in the following order:
///
/// 613.4c Layer 7c: Effects and counters that modify power and/or toughness (but don’t set power
/// and/or toughness to a specific number or value) are applied.
///
/// # See also
///
/// 613.1e Layer 5: Color-changing effects are applied.
///
/// 613.1f Layer 6: Ability-adding effects, keyword counters, ability-removing effects, and
/// effects that say an object can’t have an ability are applied.
///
/// 613.5. The application of continuous effects as described by the layer system is continually and
/// automatically performed by the game. All resulting changes to an object’s characteristics are
/// instantaneous.
///
/// 613.7. Within a layer or sublayer, determining which order effects are applied in is usually
/// done using a timestamp system. An effect with an earlier timestamp is applied before an effect
/// with a later timestamp.
///
/// # Notes
///
/// 613.1f: a keyword's triggered abilities are abilities the permanent has, so this layer pass
/// includes them (`with_keyword_triggers`), exactly as `rules::characteristics` does.
pub fn r613_1_r613_4c_layers(
    mut commands: Commands,
    cards: Query<(
        Entity,
        &cards::CardDefinition,
        &zones::InZone,
        cards::CurrentMarkers<'_>,
        Option<&counters::Counters>,
    )>,
    locked: Query<&effects::ContinuousEffect>,
    zones: zones::ZoneLookup,
) {
    for (card, definition, in_zone, current, held) in cards.iter() {
        let on_battlefield = zones.contains(BATTLEFIELD, **in_zone);
        let mut applicable: Vec<effects::ContinuousEffect> =
            locked.iter().filter(|effect| effect.affected == card).cloned().collect();
        applicable.sort_by_key(|effect| effect.timestamp);
        let characteristics = cards::Characteristics::from_printed(definition, on_battlefield)
            .with_effects(&applicable)
            .with_counters(held)
            .with_keyword_triggers();
        bevy::log::trace!(
            target: "verdigris::613.1",
            card = ?card,
            on_battlefield,
            applicable = ?applicable,
            types = ?characteristics.types,
            power_toughness = ?characteristics.power_toughness,
            "layer pass"
        );
        characteristics.write_markers(&mut commands.entity(card), current);
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::cards;
    use crate::effects;
    use crate::keywords;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};
    use vocabulary::prelude::SLIVER;

    #[test]
    fn battlefield_cards_get_derived_markers() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([
                GIANT_GROWTH,
                SILENT_SKIMMER,
                WOODLAND_CHANGELING,
            ]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [skimmer] = game.player(p1).cards_in(HAND).exactly::<1>(SILENT_SKIMMER)?;
        let [changeling] = game.player(p1).cards_in(HAND).exactly::<1>(WOODLAND_CHANGELING)?;
        game.pass_priority()?;
        assert!(
            game.get::<cards::EffectiveSubtypes>(changeling)
                .is_some_and(|subtypes| subtypes.contains(SLIVER)),
            "604.3: changeling works in every zone"
        );
        assert!(game.has::<cards::OnBattlefield>(bears));
        assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
        assert!(!game.has::<cards::OnBattlefield>(growth));
        assert!(game.pt(growth).is_none());
        assert_eq!(
            game.get::<cards::EffectiveColors>(bears).map(|colors| colors.to_vec()),
            Some(vec![cards::Color::Green])
        );
        assert_eq!(
            game.get::<cards::EffectiveColors>(skimmer).map(|colors| colors.to_vec()),
            Some(Vec::new()),
            "604.3: a card's own CDA functions in every zone"
        );
        Ok(())
    }

    #[test]
    fn jump_grants_flying_until_end_of_turn() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([JUMP]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![U]),
            P2,
        ]);
        let [jump] = game.player(p1).cards_in(HAND).exactly::<1>(JUMP)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(jump).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::flying().id)
                );
            })
            .unwrap();
        assert!(game.moved(jump).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn flying_stays_while_a_second_jump_is_active() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([JUMP, JUMP]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![U, U]),
            P2,
        ]);
        let [jump_1, jump_2] = game.player(p1).cards_in(HAND).exactly::<2>(JUMP)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(jump_1).targeting(bears),
            p1.cast(jump_2).targeting(bears).pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        let grants = game.with_query::<&effects::ContinuousEffect, usize>(|granted| {
            granted
                .iter()
                .filter(|effect| {
                    effect.affected == bears
                        && effect.modification
                            == effects::Modification::Characteristic(effects::Layered::GainKeyword(
                                keywords::flying(),
                            ))
                })
                .count()
        });
        assert_eq!(grants, 2);
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::flying().id)
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn flying_ends_at_cleanup() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([JUMP]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![U]),
            P2,
        ]);
        let [jump] = game.player(p1).cards_in(HAND).exactly::<1>(JUMP)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(jump).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::flying().id)
                );
            })
            .unwrap();
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    !answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::flying().id)
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn later_timestamp_applies_last() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GIANT_GROWTH, JUMP]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![G, U]),
            P2,
        ]);
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [jump] = game.player(p1).cards_in(HAND).exactly::<1>(JUMP)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(growth).targeting(bears),
            p1.cast(jump).targeting(bears).pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        let timestamps = game.with_query::<&effects::ContinuousEffect, Vec<u64>>(|granted| {
            granted.iter().map(|effect| effect.timestamp).collect()
        });
        assert_eq!(timestamps.len(), 2);
        assert!(timestamps[0] < timestamps[1]);
        assert_eq!(game.pt(bears), Some(crate::pt!(5, 5)));
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::flying().id)
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    #[ignore = "needs a dependency card: 613.8"]
    fn dependency_overrides_timestamp() {}
}
