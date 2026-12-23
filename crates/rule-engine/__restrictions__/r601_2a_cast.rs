use crate::COMMAND_ZONE;
use crate::HAND as HAND_ZONE;
use crate::rules::prelude::*;
use vocabulary::card_text::conditions::stack_has_keyword;
use vocabulary::card_text::filters::has_designation;
use vocabulary::keywords::epic::{CANT_CAST, EPIC};
use vocabulary::keywords::split_second;

/// 601.2a To propose the casting of a spell, a player first moves that card (or that copy of a
/// card) from where it is to the stack. It becomes the topmost object on the stack. It has all
/// the characteristics of the card (or the copy of a card) associated with it, and that player
/// becomes its controller. Any continuous effects that modify the characteristics of the spell
/// as you start casting it begin as it is put on the stack (see rule 611.2f). The spell remains
/// on the stack until it resolves, it’s countered, or a rule or effect moves it elsewhere.
///
/// # See also
///
/// 117.1a A player may cast an instant spell any time they have priority. A player may cast a
/// noninstant spell during their main phase any time they have priority and the stack is empty.
///
/// 601.2e The game checks to see if the proposed spell can legally be cast. If the proposed
/// spell is illegal, the game returns to the moment before the casting of that spell was
/// proposed (see rule 732, “Handling Illegal Actions”).
///
/// 702.50b A player can’t cast spells once a spell with epic they control resolves, but
/// effects (such as the epic ability itself) can still put copies of spells onto the stack.
///
/// # Notes
///
/// The `NOT_OWNED` restriction (`owner(X, Y)`) is not in the 601.2a text quoted above, which says
/// only that “a player first moves that card (or that copy of a card) from where it is to the
/// stack”: a card in a player’s hand is not necessarily owned by that player. The restriction
/// is kept for parity with the vocabulary copy and recorded here for a later decision.
///
/// `NOT_IN_HAND` encodes the 601.2 default ("usually the hand"). CR 601.3 allows an effect to
/// permit casting from another zone, so the restriction is waivable (e.g. 702.34a flashback).
/// 903.8 (Commander variant) also permits it: “A player may cast a commander they own from the
/// command zone.” The condition therefore allows the caster’s own commander in the command
/// zone as well as a card in hand; the additional {2} per previous cast from the command zone
/// is locked in by `601.2f` (`r903_8`).
pub fn r601_2a_cast() -> Vec<rules::Restriction> {
    vec![
        forbid(!Cast::CASTER.has_priority()).citing(cast::NO_PRIORITY),
        forbid(
            !(Cast::SPELL.is_in(HAND_ZONE.of(Cast::CASTER))
                | (Cast::SPELL.is_in(COMMAND_ZONE.of(Cast::CASTER))
                    & vocabulary::card_text::conditions::has::<cards::Commander>()
                        .of(Cast::SPELL))),
        )
        .citing(cast::NOT_IN_HAND),
        forbid(!Cast::SPELL.is_owned_by(Cast::CASTER)).citing(cast::NOT_OWNED),
        forbid(Cast::SPELL.is_a(cards::CardType::Land)).citing(cast::NOT_A_LAND).unwaivable(),
        forbid(
            !Cast::SPELL.is_a(cards::CardType::Instant)
                & !(main_phase() & stack_empty() & Cast::CASTER.is_active()),
        )
        .citing(cast::SORCERY_TIMING),
        // 702.50a: “For the rest of the game, you can’t cast spells” once a spell with
        // epic the caster controls has resolved; the caster holds the epic designation
        // from that resolution (r702_50a_epic). Unwaivable: 702.50b states the lock
        // without an exception.
        forbid(has_designation(EPIC).of(Cast::CASTER)).citing(CANT_CAST).unwaivable(),
        // 702.61a: “As long as this spell is on the stack, players can’t cast other spells”
        // while a spell with split second is on the stack. Unwaivable: 702.61a names no
        // exception for casting. The proposed spell is not on the stack yet, so the one found
        // is always another spell.
        forbid(stack_has_keyword(split_second::ID)).citing(split_second::SPLIT_SECOND).unwaivable(),
    ]
}

#[cfg(test)]
mod tests {
    use crate::datalog::assert_datalog::assert_datalog;
    use crate::datalog::relations::*;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::datalog;
    use crate::events;
    use crate::mana;
    use crate::players;
    use crate::testing;
    use crate::testing::AMBUSH_VIPER;
    use crate::testing::DIVINATION;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::LEYLINE_OF_ANTICIPATION;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::THINK_TWICE;
    use crate::testing::TestResult;
    use crate::turns;

    use super::*;

    #[test]
    fn test_usage() {
        let restrictions = r601_2a_cast();
        assert_eq!(restrictions.len(), 7);
        assert_eq!(restrictions[0].id, cast::NO_PRIORITY);
        assert_eq!(restrictions[3].id, cast::NOT_A_LAND);
        assert!(restrictions[3].unwaivable);
        assert_eq!(
            restrictions[3].condition,
            !Cast::SPELL.is_a(cards::CardType::Land)
        );
        assert_eq!(restrictions[4].id, cast::SORCERY_TIMING);
        assert_eq!(restrictions[5].id, CANT_CAST);
        assert!(restrictions[5].unwaivable);
        assert_eq!(
            restrictions[5].condition,
            !vocabulary::card_text::filters::has_designation(EPIC).of(Cast::CASTER)
        );
        assert_eq!(restrictions[6].id, split_second::SPLIT_SECOND);
        assert!(restrictions[6].unwaivable);
        assert_eq!(
            restrictions[6].condition,
            !stack_has_keyword(split_second::ID)
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        const EPIC_NAME: &str = "702.50a/epic";
        const SPLIT_SECOND_NAME: &str = "702.61/split-second";
        let datalog_rules = rules![
            violates(Cast::ID, X, Y, cast::NO_PRIORITY)
                <- candidate(Cast::ID, X, Y), !priority(Y),
                   !waived(Cast::ID, X, Y, cast::NO_PRIORITY);
            violates(Cast::ID, X, Y, cast::NOT_IN_HAND)
                <- candidate(Cast::ID, X, Y), !in_zone(X, HAND, Y), !has(X, commander),
                   !waived(Cast::ID, X, Y, cast::NOT_IN_HAND);
            violates(Cast::ID, X, Y, cast::NOT_IN_HAND)
                <- candidate(Cast::ID, X, Y), !in_zone(X, HAND, Y), !in_zone(X, COMMAND, Y),
                   !waived(Cast::ID, X, Y, cast::NOT_IN_HAND);
            violates(Cast::ID, X, Y, cast::NOT_OWNED)
                <- candidate(Cast::ID, X, Y), !owner(X, Y),
                   !waived(Cast::ID, X, Y, cast::NOT_OWNED);
            violates(Cast::ID, X, Y, cast::NOT_A_LAND)
                <- candidate(Cast::ID, X, Y), card_type(X, LAND);
            violates(Cast::ID, X, Y, cast::SORCERY_TIMING)
                <- candidate(Cast::ID, X, Y), !card_type(X, INSTANT), !step(PRECOMBAT_MAIN),
                   !step(POSTCOMBAT_MAIN), !waived(Cast::ID, X, Y, cast::SORCERY_TIMING);
            violates(Cast::ID, X, Y, cast::SORCERY_TIMING)
                <- candidate(Cast::ID, X, Y), !card_type(X, INSTANT), !stack_empty(Y),
                   !waived(Cast::ID, X, Y, cast::SORCERY_TIMING);
            violates(Cast::ID, X, Y, cast::SORCERY_TIMING)
                <- candidate(Cast::ID, X, Y), !card_type(X, INSTANT), !active(Y),
                   !waived(Cast::ID, X, Y, cast::SORCERY_TIMING);
            violates(Cast::ID, X, Y, CANT_CAST)
                <- candidate(Cast::ID, X, Y), has_designation(Y, EPIC_NAME);
            violates(Cast::ID, X, Y, split_second::SPLIT_SECOND)
                <- candidate(Cast::ID, X, Y), on_stack(S), has_keyword(S, SPLIT_SECOND_NAME)
        ];
        assert_datalog!(r601_2a_cast(), datalog_rules);
    }
    #[test]
    fn translated_cast_legal_sorcery_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([DIVINATION]), P2]);
        let [divination] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(DIVINATION)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *divination,
                caster: viewer,
            };
            let verdicts = testing::assert_new_translation_matches_old(answers, &event, viewer, 10);
            assert!(
                verdicts.iter().filter(|(rel, _)| *rel == datalog::Solver::VIOLATES).all(
                    |(_, tuple)| {
                        tuple[1] != Value::Entity(divination.to_bits())
                            || tuple[2] != Value::Entity(p1.to_bits())
                    }
                ),
                "a sorcery in hand on your own main phase with priority is castable: {verdicts:?}"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_cast_without_priority_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(2, turns::Step::PrecombatMain)
            .players([P1.hand([DIVINATION]), P2.hand([FOREST]).active()]);
        let [divination] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(DIVINATION)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *divination,
                caster: viewer,
            };
            let verdicts = testing::assert_new_translation_matches_old(answers, &event, viewer, 10);
            assert!(
                verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(divination.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::NO_PRIORITY.card),
                    ]
                )),
                "casting without priority violates PRIORITY"
            );
        })
        .unwrap();
        let _ = p2;
        Ok(())
    }

    #[test]
    fn translated_cast_opponents_battlefield_card_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1, P2.battlefield([FOREST])]);
        let [theirs] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *theirs,
                caster: viewer,
            };
            let verdicts = testing::assert_new_translation_matches_old(answers, &event, viewer, 10);
            for id in [events::cast::NOT_IN_HAND.card, events::cast::NOT_OWNED.card] {
                assert!(
                    verdicts.contains(&(
                        datalog::Solver::VIOLATES,
                        vec![
                            Value::Sym(*events::Cast::ID),
                            Value::Entity(theirs.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(id),
                        ]
                    )),
                    "an opponent's battlefield card is neither in hand nor owned ({id})"
                );
            }
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_cast_own_battlefield_card_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *bears,
                caster: viewer,
            };
            let verdicts = testing::assert_new_translation_matches_old(answers, &event, viewer, 10);
            assert!(
                verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(bears.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::NOT_IN_HAND.card),
                    ]
                )),
                "a creature on the battlefield is not in hand"
            );
            assert!(
                !verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(bears.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::NOT_OWNED.card),
                    ]
                )),
                "a creature its player owns passes OWNS"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_cast_land_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(FOREST)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *forest,
                caster: viewer,
            };
            let verdicts = testing::assert_new_translation_matches_old(answers, &event, viewer, 10);
            assert!(
                verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(forest.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::NOT_A_LAND.card),
                    ]
                )),
                "a land cannot be cast as a spell"
            );
            assert!(
                !verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(forest.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::SORCERY_TIMING.card),
                    ]
                )),
                "timing is about instants versus sorceries, not about lands"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_cast_sorcery_on_opponents_turn_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(2, turns::Step::PrecombatMain)
            .players([P1.hand([DIVINATION]), P2.hand([FOREST]).active()]);
        let [divination] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(DIVINATION)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *divination,
                caster: viewer,
            };
            let verdicts = testing::assert_new_translation_matches_old(answers, &event, viewer, 10);
            assert!(
                verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(divination.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::SORCERY_TIMING.card),
                    ]
                )),
                "a sorcery cannot be cast on an opponent's turn"
            );
        })
        .unwrap();
        let _ = p2;
        Ok(())
    }

    #[test]
    fn translated_cast_sorcery_during_combat_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::builder()
            .turn(1, turns::Step::DeclareAttackers)
            .players([P1.hand([DIVINATION]), P2]);
        let [divination] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(DIVINATION)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *divination,
                caster: viewer,
            };
            let verdicts = testing::assert_new_translation_matches_old(answers, &event, viewer, 10);
            assert!(
                verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(divination.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::SORCERY_TIMING.card),
                    ]
                )),
                "a sorcery cannot be cast during combat"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_cast_sorcery_with_a_non_empty_stack_matches_the_hand_written_rules() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, DIVINATION]).mana_pool(mana![R, 2, U]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(LIGHTNING_BOLT)?;
        let [divination] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(DIVINATION)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *divination,
                caster: viewer,
            };
            let verdicts = testing::assert_new_translation_matches_old(answers, &event, viewer, 10);
            assert!(
                verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(divination.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::SORCERY_TIMING.card),
                    ]
                )),
                "a sorcery cannot be cast while the stack is not empty"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_cast_instant_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(LIGHTNING_BOLT)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *bolt,
                caster: viewer,
            };
            let verdicts = testing::assert_new_translation_matches_old(answers, &event, viewer, 10);
            assert!(
                !verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(bolt.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::SORCERY_TIMING.card),
                    ]
                )),
                "an instant can be cast any time its caster has priority"
            );
        })
        .unwrap();
        let _ = p2;
        Ok(())
    }

    #[test]
    fn translated_cast_flash_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.hand([AMBUSH_VIPER]).mana_pool(mana![1, G]),
                P2.hand([FOREST]).active(),
            ]);
        let [ambush_viper] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(AMBUSH_VIPER)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *ambush_viper,
                caster: viewer,
            };
            let verdicts = testing::assert_new_translation_matches_old(answers, &event, viewer, 10);
            assert!(
                !verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(ambush_viper.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::SORCERY_TIMING.card),
                    ]
                )),
                "flash waives TIMING on an opponent's turn"
            );
        })
        .unwrap();
        let _ = p2;
        Ok(())
    }

    #[test]
    fn translated_cast_leyline_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([LEYLINE_OF_ANTICIPATION]).hand([DIVINATION]).mana_pool(mana![2, U]),
                P2.hand([FOREST]).active(),
            ]);
        let [divination] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(DIVINATION)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *divination,
                caster: viewer,
            };
            let verdicts = testing::assert_new_translation_matches_old(answers, &event, viewer, 10);
            assert!(
                !verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(divination.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::SORCERY_TIMING.card),
                    ]
                )),
                "Leyline of Anticipation waives TIMING on an opponent's turn"
            );
        })
        .unwrap();
        let _ = p2;
        Ok(())
    }

    #[test]
    fn translated_cast_not_in_hand_flashback_graveyard_matches_the_hand_written_rules() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.graveyard([THINK_TWICE, GRIZZLY_BEARS]),
            P2.graveyard([THINK_TWICE]),
        ]);
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        let [bears] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        let [opponents_think_twice] =
            game.player(p2).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            for (spell, should_violate, label) in [
                (*think_twice, false, "flashback spell in owner's graveyard"),
                (*bears, true, "non-flashback card in graveyard"),
                (
                    *opponents_think_twice,
                    true,
                    "flashback spell in opponent's graveyard",
                ),
            ] {
                let event = events::Cast {
                    spell,
                    caster: viewer,
                };
                let verdicts =
                    testing::assert_new_translation_matches_old(answers, &event, viewer, 10);
                let has_not_in_hand = verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(spell.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::NOT_IN_HAND.card),
                    ],
                ));
                assert_eq!(
                    has_not_in_hand, should_violate,
                    "{label}: NOT_IN_HAND violation mismatch"
                );
            }
        })
        .unwrap();
        Ok(())
    }
}
