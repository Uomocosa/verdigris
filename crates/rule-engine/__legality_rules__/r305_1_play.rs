use crate::HAND as HAND_ZONE;
use crate::cards;
use crate::events;
use crate::rules;

#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_candidate;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_card_type;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_in_zone;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_object;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_owner;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_player;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_priority;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_stack_empty;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_step;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_violates;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_waived;
#[cfg(test)]
use frogmyr::rules;
#[cfg(test)]
use vocabulary::rules::traits::event::Event;

#[cfg(test)]
const PLAY: &str = events::Play::ID.0;
#[cfg(test)]
const PRIORITY: &str = events::play::NO_PRIORITY.card;
#[cfg(test)]
const LAND_CARD: &str = events::play::NOT_A_LAND_CARD.card;
#[cfg(test)]
const FROM_HAND: &str = events::play::NOT_IN_HAND.card;
#[cfg(test)]
const MAIN_PHASE: &str = events::play::NOT_MAIN_PHASE.card;
#[cfg(test)]
const EMPTY_STACK: &str = events::play::STACK_NOT_EMPTY.card;
#[cfg(test)]
const OWNS: &str = events::play::NOT_OWNED.card;
#[cfg(test)]
const LAND: &str = "Land";
#[cfg(test)]
const HAND: &str = "Hand";
#[cfg(test)]
const PRECOMBAT_MAIN: &str = "PrecombatMain";
#[cfg(test)]
const POSTCOMBAT_MAIN: &str = "PostcombatMain";

/// 305.1. A player who has priority may play a land card from their hand during a main
/// phase of their turn when the stack is empty. Playing a land is a special action; it doesn’t
/// use the stack (see rule 116). Rather, the player simply puts the land onto the battlefield.
/// Since the land doesn’t go on the stack, it is never a spell, and players can’t respond to it
/// with instants or activated abilities.
///
/// # Notes
///
/// The `OWNS` restriction (`owner(C, P)`) is not in the 305.1 text quoted above, which says
/// only “a player … may play a land card from their hand”: a card in a player’s hand is not
/// necessarily owned by that player. The restriction is kept for parity with the vocabulary
/// copy and recorded here for a later decision.
pub fn r305_1_play() -> Vec<rules::Restriction> {
    vec![
        events::play::NO_PRIORITY.restriction(rules::has_priority(events::Play::PLAYER)),
        events::play::NOT_A_LAND_CARD
            .restriction(rules::card_type(cards::CardType::Land).of(events::Play::CARD)),
        events::play::NOT_IN_HAND
            .restriction(rules::in_zone(HAND_ZONE, events::Play::PLAYER).of(events::Play::CARD)),
        events::play::NOT_MAIN_PHASE.restriction(rules::main_phase()),
        events::play::STACK_NOT_EMPTY.restriction(rules::stack_empty()),
        events::play::NOT_OWNED.restriction(
            rules::points_to::<cards::Owner>(events::Play::PLAYER).of(events::Play::CARD),
        ),
    ]
}

#[cfg(test)]
use crate::legality_rules;

#[cfg(test)]
pub fn expected() -> Vec<frogmyr::Rule> {
    rules![
        candidate(PLAY, C, P) <- object(C), player(P);
        violates(PLAY, C, P, PRIORITY) <- candidate(PLAY, C, P), !priority(P), !waived(PLAY, C, P, PRIORITY);
        violates(PLAY, C, P, LAND_CARD) <- candidate(PLAY, C, P), !card_type(C, LAND), !waived(PLAY, C, P, LAND_CARD);
        violates(PLAY, C, P, FROM_HAND) <- candidate(PLAY, C, P), !in_zone(C, HAND, P), !waived(PLAY, C, P, FROM_HAND);
        violates(PLAY, C, P, MAIN_PHASE) <- candidate(PLAY, C, P), !step(PRECOMBAT_MAIN), !step(POSTCOMBAT_MAIN), !waived(PLAY, C, P, MAIN_PHASE);
        violates(PLAY, C, P, EMPTY_STACK) <- candidate(PLAY, C, P), !stack_empty(P), !waived(PLAY, C, P, EMPTY_STACK);
        violates(PLAY, C, P, OWNS) <- candidate(PLAY, C, P), !owner(C, P), !waived(PLAY, C, P, OWNS)
    ]
}

#[cfg(test)]
pub fn expected_play() -> Vec<frogmyr::Rule> {
    let mut combined = expected();
    combined.extend(legality_rules::r305_2_land_plays::expected());
    combined.extend(legality_rules::r305_3_own_turn::expected());
    combined
}

#[cfg(test)]
mod tests {
    use frogmyr::Value;

    use crate::BATTLEFIELD;
    use crate::HAND;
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
    use vocabulary::rules::traits::event::Event;

    use super::expected_play;

    #[test]
    fn test_usage() {
        assert_eq!(
            expected_play().len(),
            9,
            "candidate plus one hand-written violates rule per Play restriction"
        );
    }

    #[test]
    fn translated_play_legal_land_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *forest,
                player: viewer,
            };
            let verdicts = legality_rules::assert_translation_matches::assert_translation_matches(
                answers,
                &event,
                viewer,
                expected_play(),
                8,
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
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *forest,
                player: viewer,
            };
            let verdicts = legality_rules::assert_translation_matches::assert_translation_matches(
                answers,
                &event,
                viewer,
                expected_play(),
                8,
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
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *bears,
                player: viewer,
            };
            let verdicts = legality_rules::assert_translation_matches::assert_translation_matches(
                answers,
                &event,
                viewer,
                expected_play(),
                8,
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
            let verdicts = legality_rules::assert_translation_matches::assert_translation_matches(
                answers,
                &event,
                viewer,
                expected_play(),
                8,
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
            let verdicts = legality_rules::assert_translation_matches::assert_translation_matches(
                answers,
                &event,
                viewer,
                expected_play(),
                8,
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
        let [first, second] = game.player(p1).cards_in(HAND).exactly::<2>(FOREST)?;
        game.play([p1.play_land(first)])?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *second,
                player: viewer,
            };
            let verdicts = legality_rules::assert_translation_matches::assert_translation_matches(
                answers,
                &event,
                viewer,
                expected_play(),
                8,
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
        let [first, second, third] = game.player(p1).cards_in(HAND).exactly::<3>(FOREST)?;
        game.play([p1.play_land(first)])?;
        game.play([p1.play_land(second)])?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *third,
                player: viewer,
            };
            let verdicts = legality_rules::assert_translation_matches::assert_translation_matches(
                answers,
                &event,
                viewer,
                expected_play(),
                8,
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
