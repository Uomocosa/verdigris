use bevy::prelude::{Commands, MessageReader, ParamSet, Query, Res, With};

use crate::GameMut;
use crate::HAND;
use crate::RESOLUTION_CAUSE;
use crate::STACK;
use crate::cards;
use crate::keywords;
use crate::rules;
use crate::stack;
use crate::zones;

/// 608.2n As the final part of an instant or sorcery spell’s resolution, the spell is put into its
/// owner’s graveyard. As the final part of an ability’s resolution, the ability is removed from the
/// stack and ceases to exist.
///
/// # Notes
///
/// 702.88a rebound (“If this spell was cast from your hand, instead of putting it into your
/// graveyard as it resolves, exile it and, at the beginning of your next upkeep, you may cast
/// this card from exile without paying its mana cost”) modifies this last step for a rebound
/// spell cast from its owner's hand: the spell is exiled instead, with the rebound delayed
/// triggered ability as the move's follow-up effect, created on the new object in exile
/// (400.7j, 603.7a; see the rebound keyword file). That is read here, in the rule that performs
/// the move, from `keywords::rebound()` and `stack::CastFromZone`.
pub fn r608_2n_graveyard(
    mut resolutions: MessageReader<stack::Resolution>,
    mut graveyards: zones::MoveAnnouncer,
    mut commands: Commands,
    abilities: Query<&zones::InZone, With<stack::AbilityOnStack>>,
    copies: Query<(), With<stack::SpellCopy>>,
    card_copies: Query<&cards::CardDefinition, With<stack::CardCopy>>,
    spells: Query<(
        &cards::CardDefinition,
        &zones::InZone,
        &cards::Owner,
        Option<&stack::CastFromZone>,
    )>,
    zones: zones::ZoneLookup,
    may: Res<stack::ResolutionMayState>,
    mut game_and_answers: ParamSet<(GameMut, rules::Rules)>,
) {
    let may = may.into_inner();
    for resolution in resolutions.read() {
        let spell = **resolution;
        bevy::log::trace!(
            target: "verdigris::608.2n",
            ?spell,
            pending = ?may.pending,
            held_instruction = may.pending_effect.is_some(),
            "608.2n: check whether the object finished resolving"
        );
        if may.pending == Some(spell) {
            continue;
        }
        if let Ok(in_zone) = abilities.get(spell) {
            if zones.contains(STACK, **in_zone) {
                commands.entity(spell).despawn();
            }
            game_and_answers.p0().resume_priority();
            continue;
        }
        if copies.get(spell).is_ok() {
            commands.entity(spell).despawn();
            game_and_answers.p0().resume_priority();
            continue;
        }
        if let Ok(definition) = card_copies.get(spell)
            && definition.type_line.types.iter().any(|card_type| {
                matches!(
                    card_type,
                    cards::CardType::Instant | cards::CardType::Sorcery
                )
            })
        {
            commands.entity(spell).despawn();
            game_and_answers.p0().resume_priority();
            continue;
        }
        let Ok((definition, in_zone, owner, cast_from)) = spells.get(spell) else {
            continue;
        };
        if !zones.contains(STACK, **in_zone) {
            continue;
        }
        let is_instant_or_sorcery = definition.type_line.types.iter().any(|card_type| {
            matches!(
                card_type,
                cards::CardType::Instant | cards::CardType::Sorcery
            )
        });
        if !is_instant_or_sorcery {
            continue;
        }
        let cast_from_hand =
            cast_from.is_some_and(|from| zones.find(HAND, Some(**owner)) == Some(**from));
        let has_rebound = {
            let answers = game_and_answers.p1();
            answers.characteristics(spell, false).keywords.contains(&keywords::rebound())
        };
        if has_rebound && cast_from_hand {
            graveyards.to_exile(
                spell,
                RESOLUTION_CAUSE,
                Some(Box::new(keywords::rebound_delayed())),
            );
        } else {
            graveyards.to_graveyard(spell, RESOLUTION_CAUSE);
        }
        game_and_answers.p0().resume_priority();
    }
}

#[cfg(test)]
mod tests {
    use crate::mana;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND};

    #[test]
    fn resolved_instant_goes_to_graveyard() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
        assert!(game.player(p1).cards_in(GRAVEYARD).has(LIGHTNING_BOLT));
        Ok(())
    }

    #[test]
    fn faithless_salvaging_cast_from_hand_exiles_and_declining_rebound_at_the_next_upkeep_leaves_it_exiled()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FAITHLESS_SALVAGING, GRIZZLY_BEARS]).mana_pool(mana![1, R]),
            P2,
        ]);
        let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
        let [discarded] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(salvaging).pass_priority(), p2.pass_priority()])?;
        for _ in 0..10 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        game.play([p1.discard([discarded])])?;
        game.tick();
        game.tick();
        assert!(game.moved(discarded).to(GRAVEYARD).of(p1));
        assert!(
            game.moved(salvaging).to(EXILE).of(p1),
            "702.88a rebound exiles it"
        );
        assert!(!game.card(salvaging).is_in(GRAVEYARD).of(p1));
        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(FAITHLESS_SALVAGING)?;
        assert_eq!(game.mana_pool(p1), mana![], "the {{1}}{{R}} salvaging cost");

        let err = game.play([p1.cast(exiled)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&crate::actions::Rejected::CannotCast {
                spell: exiled.into()
            }),
            "702.88a: not castable until the next upkeep"
        );

        for _ in 0..40 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority_all()?;
        }
        assert!(
            game.pending_choice().is_some(),
            "the rebound trigger asks at the upkeep"
        );
        game.play([p1.decline()])?;
        game.tick();
        game.tick();
        assert!(
            game.card(exiled).is_in(EXILE).of(p1),
            "declining leaves it in exile"
        );
        assert!(!game.stack().has(FAITHLESS_SALVAGING));

        for _ in 0..40 {
            let turn = *game.turn();
            if turn.number == 3 && turn.active == p1.id && turn.step == turns::Step::PrecombatMain {
                break;
            }
            game.pass_priority_all()?;
        }
        let err = game.play([p1.cast(exiled)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&crate::actions::Rejected::CannotCast {
                spell: exiled.into()
            }),
            "702.88a: after declining, the trigger is gone and the card stays exiled"
        );
        assert!(game.card(exiled).is_in(EXILE).of(p1));
        Ok(())
    }

    #[test]
    fn a_rebound_card_exiled_by_another_effect_cannot_be_cast_for_free_from_exile() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.exile([FAITHLESS_SALVAGING]).mana_pool(mana![1, R]), P2]);
        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(FAITHLESS_SALVAGING)?;
        let err = game.play([p1.cast(exiled)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&crate::actions::Rejected::CannotCast {
                spell: exiled.into()
            })
        );
        assert!(game.card(exiled).is_in(EXILE).of(p1));
        assert_eq!(game.mana_pool(p1), mana![1, R]);
        Ok(())
    }

    #[test]
    fn leyline_of_the_void_exiles_a_resolved_instant_instead_of_burying_it() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([LEYLINE_OF_THE_VOID]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bolt).to(EXILE).of(p1));
        assert!(!game.card(bolt).is_in(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn leyline_of_the_void_exiles_an_opponents_discarded_card() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MIND_ROT]).mana_pool(mana![2, B]).battlefield([LEYLINE_OF_THE_VOID]),
            P2.hand([GRIZZLY_BEARS]),
        ]);
        let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
        let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(mind_rot).targeting(p2).end_turn(), p2.end_turn()])?;
        assert!(game.moved(bears).to(EXILE).of(p2));
        assert!(!game.card(bears).is_in(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn leyline_of_the_void_exiles_a_card_an_opponent_owns_but_you_control() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MURDER]).mana_pool(mana![1, B, B]),
            P2.battlefield([LEYLINE_OF_THE_VOID]).battlefield_owned_by(&P1, [GRIZZLY_BEARS]),
        ]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(EXILE).of(p1));
        assert!(!game.card(bears).is_in(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn leyline_of_the_void_buries_a_card_you_own_that_an_opponent_controls() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LEYLINE_OF_THE_VOID]),
            P2.hand([MURDER])
                .mana_pool(mana![1, B, B])
                .battlefield_owned_by(&P1, [GRIZZLY_BEARS])
                .active(),
        ]);
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        assert!(!game.card(bears).is_in(EXILE).of(p1));
        Ok(())
    }

    #[test]
    fn a_creature_only_replacement_exiles_a_nontoken_creature_an_opponent_controls() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MURDER]).mana_pool(mana![1, B, B]).battlefield([TEST_KALITAS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(EXILE).of(p2));
        Ok(())
    }
}
