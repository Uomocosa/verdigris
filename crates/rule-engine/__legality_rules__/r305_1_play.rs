use crate::HAND as HAND_ZONE;
use crate::legality::prelude::*;

/// 305.1. A player who has priority may play a land card from their hand during a main
/// phase of their turn when the stack is empty. Playing a land is a special action; it doesn’t
/// use the stack (see rule 116). Rather, the player simply puts the land onto the battlefield.
/// Since the land doesn’t go on the stack, it is never a spell, and players can’t respond to it
/// with instants or activated abilities.
///
/// # Notes
///
/// The `NOT_OWNED` restriction (`owner(C, P)`) is not in the 305.1 text quoted above, which says
/// only “a player … may play a land card from their hand”: a card in a player’s hand is not
/// necessarily owned by that player. The restriction is kept for parity with the vocabulary
/// copy and recorded here for a later decision.
pub fn r305_1_play() -> Vec<rules::Restriction> {
    vec![
        forbid(!Play::PLAYER.has_priority()).citing(play::NO_PRIORITY),
        forbid(!Play::CARD.is_a(cards::CardType::Land)).citing(play::NOT_A_LAND_CARD),
        forbid(!Play::CARD.is_in(HAND_ZONE, Play::PLAYER)).citing(play::NOT_IN_HAND),
        forbid(!main_phase()).citing(play::NOT_MAIN_PHASE),
        forbid(!stack_empty()).citing(play::STACK_NOT_EMPTY),
        forbid(!Play::CARD.is_owned_by(Play::PLAYER)).citing(play::NOT_OWNED),
    ]
}

#[cfg(test)]
mod tests {
    use frogmyr::Value;
    use vocabulary::rules::traits::event::Event;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::legality;
    use crate::legality_rules;
    use crate::mana;
    use crate::players;
    use crate::testing::AZUSA_LOST_BUT_SEEKING;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use crate::turns;

    use super::*;

    #[test]
    fn test_usage() {
        let restrictions = r305_1_play();
        assert_eq!(restrictions.len(), 6);
        assert_eq!(restrictions[0].id, play::NO_PRIORITY);
        assert_eq!(restrictions[0].condition, !!Play::PLAYER.has_priority());
        assert_eq!(restrictions[5].id, play::NOT_OWNED);
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(Play::ID, C, P, play::NO_PRIORITY)
                <- candidate(Play::ID, C, P), !priority(P),
                   !waived(Play::ID, C, P, play::NO_PRIORITY);
            violates(Play::ID, C, P, play::NOT_A_LAND_CARD)
                <- candidate(Play::ID, C, P), !card_type(C, LAND),
                   !waived(Play::ID, C, P, play::NOT_A_LAND_CARD);
            violates(Play::ID, C, P, play::NOT_IN_HAND)
                <- candidate(Play::ID, C, P), !in_zone(C, HAND, P),
                   !waived(Play::ID, C, P, play::NOT_IN_HAND);
            violates(Play::ID, C, P, play::NOT_MAIN_PHASE)
                <- candidate(Play::ID, C, P), !step(PRECOMBAT_MAIN), !step(POSTCOMBAT_MAIN),
                   !waived(Play::ID, C, P, play::NOT_MAIN_PHASE);
            violates(Play::ID, C, P, play::STACK_NOT_EMPTY)
                <- candidate(Play::ID, C, P), !stack_empty(P),
                   !waived(Play::ID, C, P, play::STACK_NOT_EMPTY);
            violates(Play::ID, C, P, play::NOT_OWNED)
                <- candidate(Play::ID, C, P), !owner(C, P),
                   !waived(Play::ID, C, P, play::NOT_OWNED)
        ];
        assert_datalog!(r305_1_play(), datalog_rules);
    }
    #[test]
    fn translated_play_legal_land_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(FOREST)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *forest,
                player: viewer,
            };
            let verdicts =
                legality_rules::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 8,
                );
            assert!(
                !verdicts.contains(&(
                    legality::DatalogLegality::VIOLATES,
                    vec![
                        Value::Sym(*events::Play::ID),
                        Value::Entity(forest.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::play::NO_PRIORITY.card),
                    ]
                )),
                "the player with priority passes PRIORITY"
            );
            assert!(
                !verdicts.contains(&(
                    legality::DatalogLegality::VIOLATES,
                    vec![
                        Value::Sym(*events::Play::ID),
                        Value::Entity(forest.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::play::NO_LAND_PLAYS_LEFT.card),
                    ]
                )),
                "the first land of the turn passes LAND_PLAYS"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_play_combat_and_stack_match_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(1, turns::Step::DeclareAttackers)
            .players([P1.hand([LIGHTNING_BOLT, FOREST]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(LIGHTNING_BOLT)?;
        let [forest] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(FOREST)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *forest,
                player: viewer,
            };
            let verdicts =
                legality_rules::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 8,
                );
            assert!(
                verdicts.contains(&(
                    legality::DatalogLegality::VIOLATES,
                    vec![
                        Value::Sym(*events::Play::ID),
                        Value::Entity(forest.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::play::NOT_MAIN_PHASE.card),
                    ]
                )),
                "combat is not a main phase"
            );
            assert!(
                verdicts.contains(&(
                    legality::DatalogLegality::VIOLATES,
                    vec![
                        Value::Sym(*events::Play::ID),
                        Value::Entity(forest.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::play::STACK_NOT_EMPTY.card),
                    ]
                )),
                "a spell on the stack empties nothing"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_play_opponents_turn_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(2, turns::Step::PrecombatMain)
            .players([P1.hand([GRIZZLY_BEARS]), P2.hand([FOREST]).active()]);
        let [bears] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *bears,
                player: viewer,
            };
            let verdicts =
                legality_rules::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 8,
                );
            for id in [
                events::play::NOT_OWN_TURN.card,
                events::play::NO_PRIORITY.card,
                events::play::NOT_A_LAND_CARD.card,
            ] {
                assert!(
                    verdicts.contains(&(
                        legality::DatalogLegality::VIOLATES,
                        vec![
                            Value::Sym(*events::Play::ID),
                            Value::Entity(bears.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(id),
                        ]
                    )),
                    "a non-land played without priority on the opponent's turn violates {id}"
                );
            }
        })
        .unwrap();
        let _ = p2;
        Ok(())
    }

    #[test]
    fn translated_play_opponents_land_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1, P2.battlefield([FOREST])]);
        let [theirs] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *theirs,
                player: viewer,
            };
            let verdicts =
                legality_rules::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 8,
                );
            for id in [events::play::NOT_IN_HAND.card, events::play::NOT_OWNED.card] {
                assert!(
                    verdicts.contains(&(
                        legality::DatalogLegality::VIOLATES,
                        vec![
                            Value::Sym(*events::Play::ID),
                            Value::Entity(theirs.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(id),
                        ]
                    )),
                    "an opponent's land is neither in hand nor owned ({id})"
                );
            }
            assert!(
                !verdicts.contains(&(
                    legality::DatalogLegality::VIOLATES,
                    vec![
                        Value::Sym(*events::Play::ID),
                        Value::Entity(theirs.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::play::NOT_A_LAND_CARD.card),
                    ]
                )),
                "an opponent's land is still a land"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_play_battlefield_land_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([FOREST]), P2]);
        let [land] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *land,
                player: viewer,
            };
            let verdicts =
                legality_rules::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 8,
                );
            assert!(
                verdicts.iter().any(|tuple| *tuple
                    == (
                        legality::DatalogLegality::VIOLATES,
                        vec![
                            Value::Sym(*events::Play::ID),
                            Value::Entity(land.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(events::play::NOT_IN_HAND.card),
                        ]
                    )),
                "a land on the battlefield is not in hand"
            );
            assert!(
                !verdicts.iter().any(|tuple| *tuple
                    == (
                        legality::DatalogLegality::VIOLATES,
                        vec![
                            Value::Sym(*events::Play::ID),
                            Value::Entity(land.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(events::play::NOT_OWNED.card),
                        ]
                    )),
                "a land its player owns passes OWNS"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_play_second_land_uses_up_the_land_play() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([FOREST, FOREST]), P2]);
        let [first, second] = game.player(p1).cards_in(HAND_ZONE).exactly::<2>(FOREST)?;
        game.play([p1.play_land(first)])?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *second,
                player: viewer,
            };
            let verdicts =
                legality_rules::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 8,
                );
            assert!(
                verdicts.iter().any(|tuple| *tuple
                    == (
                        legality::DatalogLegality::VIOLATES,
                        vec![
                            Value::Sym(*events::Play::ID),
                            Value::Entity(second.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(events::play::NO_LAND_PLAYS_LEFT.card),
                        ]
                    )),
                "the second land of the turn uses up the one land play"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_play_azusa_waives_the_third_land_play() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.battlefield([AZUSA_LOST_BUT_SEEKING]).hand([FOREST, FOREST, FOREST]),
            P2,
        ]);
        let [first, second, third] = game.player(p1).cards_in(HAND_ZONE).exactly::<3>(FOREST)?;
        game.play([p1.play_land(first)])?;
        game.play([p1.play_land(second)])?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *third,
                player: viewer,
            };
            let verdicts =
                legality_rules::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 8,
                );
            assert!(
                !verdicts.iter().any(|tuple| *tuple
                    == (
                        legality::DatalogLegality::VIOLATES,
                        vec![
                            Value::Sym(*events::Play::ID),
                            Value::Entity(third.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(events::play::NO_LAND_PLAYS_LEFT.card),
                        ]
                    )),
                "Azusa's two additional land plays cover the third land"
            );
        })
        .unwrap();
        Ok(())
    }
}
