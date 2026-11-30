use crate::HAND as HAND_ZONE;
use crate::cards;
use crate::events;
use crate::rules;

#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_active;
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
const CAST: &str = events::Cast::ID.0;
#[cfg(test)]
const PRIORITY: &str = events::cast::PRIORITY.card;
#[cfg(test)]
const FROM_HAND: &str = events::cast::FROM_HAND.card;
#[cfg(test)]
const OWNS: &str = events::cast::OWNS.card;
#[cfg(test)]
const NOT_A_LAND: &str = events::cast::NOT_A_LAND.card;
#[cfg(test)]
const TIMING: &str = events::cast::TIMING.card;
#[cfg(test)]
const LAND: &str = "Land";
#[cfg(test)]
const INSTANT: &str = "Instant";
#[cfg(test)]
const HAND: &str = "Hand";
#[cfg(test)]
const PRECOMBAT_MAIN: &str = "PrecombatMain";
#[cfg(test)]
const POSTCOMBAT_MAIN: &str = "PostcombatMain";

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
/// # Notes
///
/// The `OWNS` restriction (`owner(C, P)`) is not in the 601.2a text quoted above, which says
/// only that “a player first moves that card (or that copy of a card) from where it is to the
/// stack”: a card in a player’s hand is not necessarily owned by that player. The restriction
/// is kept for parity with the vocabulary copy and recorded here for a later decision.
pub fn r601_2a_cast() -> Vec<rules::Restriction> {
    vec![
        events::cast::PRIORITY.restriction(rules::has_priority(events::Cast::CASTER)),
        events::cast::FROM_HAND
            .restriction(rules::in_zone(HAND_ZONE, events::Cast::CASTER).of(events::Cast::SPELL)),
        events::cast::OWNS.restriction(
            rules::points_to::<cards::Owner>(events::Cast::CASTER).of(events::Cast::SPELL),
        ),
        events::cast::NOT_A_LAND
            .restriction((!rules::card_type(cards::CardType::Land)).of(events::Cast::SPELL))
            .unwaivable(),
        events::cast::TIMING.restriction(
            rules::card_type(cards::CardType::Instant).of(events::Cast::SPELL)
                | (rules::main_phase()
                    & rules::stack_empty()
                    & rules::active_player(events::Cast::CASTER)),
        ),
    ]
}

#[cfg(test)]
pub fn expected() -> Vec<frogmyr::Rule> {
    rules![
        candidate(CAST, C, P) <- object(C), player(P);
        violates(CAST, C, P, PRIORITY) <- candidate(CAST, C, P), !priority(P), !waived(CAST, C, P, PRIORITY);
        violates(CAST, C, P, FROM_HAND) <- candidate(CAST, C, P), !in_zone(C, HAND, P), !waived(CAST, C, P, FROM_HAND);
        violates(CAST, C, P, OWNS) <- candidate(CAST, C, P), !owner(C, P), !waived(CAST, C, P, OWNS);
        violates(CAST, C, P, NOT_A_LAND) <- candidate(CAST, C, P), card_type(C, LAND);
        violates(CAST, C, P, TIMING) <- candidate(CAST, C, P), !card_type(C, INSTANT), !step(PRECOMBAT_MAIN), !step(POSTCOMBAT_MAIN), !waived(CAST, C, P, TIMING);
        violates(CAST, C, P, TIMING) <- candidate(CAST, C, P), !card_type(C, INSTANT), !stack_empty(P), !waived(CAST, C, P, TIMING);
        violates(CAST, C, P, TIMING) <- candidate(CAST, C, P), !card_type(C, INSTANT), !active(P), !waived(CAST, C, P, TIMING)
    ]
}

#[cfg(test)]
mod tests {
    use frogmyr::Value;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::events;
    use crate::legality;
    use crate::mana;
    use crate::players;
    use crate::testing::AMBUSH_VIPER;
    use crate::testing::DIVINATION;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::LEYLINE_OF_ANTICIPATION;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use crate::turns;
    use vocabulary::rules::traits::event::Event;

    use super::expected;

    #[test]
    fn translated_cast_legal_sorcery_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([DIVINATION]), P2]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *divination,
                caster: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Cast>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Cast>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                translated.iter().filter(|rule| *rule.head.rel == "violates").count(),
                5,
                "one translated violates rule per Cast restriction"
            );
            assert_eq!(
                legality::DatalogLegality::compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    expected(),
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            assert!(
                derived.iter().filter(|(rel, _)| *rel == legality::DatalogLegality::VIOLATES).all(
                    |(_, tuple)| {
                        tuple[1] != Value::Entity(divination.to_bits())
                            || tuple[2] != Value::Entity(p1.to_bits())
                    }
                ),
                "a sorcery in hand on your own main phase with priority is castable: {:?}",
                derived
                    .iter()
                    .filter(|(rel, _)| *rel == legality::DatalogLegality::VIOLATES)
                    .collect::<Vec<_>>()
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
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *divination,
                caster: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Cast>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Cast>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                legality::DatalogLegality::compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    expected(),
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            assert!(
                derived.contains(
                    &legality::DatalogLegality::VIOLATES,
                    &[
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(divination.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::PRIORITY.card),
                    ]
                ),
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
            let candidate = legality::DatalogLegality::candidate_for::<events::Cast>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Cast>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                legality::DatalogLegality::compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    expected(),
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            for id in [events::cast::FROM_HAND.card, events::cast::OWNS.card] {
                assert!(
                    derived.contains(
                        &legality::DatalogLegality::VIOLATES,
                        &[
                            Value::Sym(*events::Cast::ID),
                            Value::Entity(theirs.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(id),
                        ]
                    ),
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
            let candidate = legality::DatalogLegality::candidate_for::<events::Cast>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Cast>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                legality::DatalogLegality::compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    expected(),
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            assert!(
                derived.contains(
                    &legality::DatalogLegality::VIOLATES,
                    &[
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(bears.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::FROM_HAND.card),
                    ]
                ),
                "a creature on the battlefield is not in hand"
            );
            assert!(
                !derived.contains(
                    &legality::DatalogLegality::VIOLATES,
                    &[
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(bears.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::OWNS.card),
                    ]
                ),
                "a creature its player owns passes OWNS"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_cast_land_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *forest,
                caster: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Cast>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Cast>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                legality::DatalogLegality::compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    expected(),
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            assert!(
                derived.contains(
                    &legality::DatalogLegality::VIOLATES,
                    &[
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(forest.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::NOT_A_LAND.card),
                    ]
                ),
                "a land cannot be cast as a spell"
            );
            assert!(
                !derived.contains(
                    &legality::DatalogLegality::VIOLATES,
                    &[
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(forest.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::TIMING.card),
                    ]
                ),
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
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *divination,
                caster: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Cast>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Cast>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                legality::DatalogLegality::compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    expected(),
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            assert!(
                derived.contains(
                    &legality::DatalogLegality::VIOLATES,
                    &[
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(divination.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::TIMING.card),
                    ]
                ),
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
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *divination,
                caster: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Cast>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Cast>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                legality::DatalogLegality::compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    expected(),
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            assert!(
                derived.contains(
                    &legality::DatalogLegality::VIOLATES,
                    &[
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(divination.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::TIMING.card),
                    ]
                ),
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
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *divination,
                caster: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Cast>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Cast>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                legality::DatalogLegality::compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    expected(),
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            assert!(
                derived.contains(
                    &legality::DatalogLegality::VIOLATES,
                    &[
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(divination.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::TIMING.card),
                    ]
                ),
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
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *bolt,
                caster: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Cast>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Cast>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                legality::DatalogLegality::compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    expected(),
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            assert!(
                !derived.contains(
                    &legality::DatalogLegality::VIOLATES,
                    &[
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(bolt.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::TIMING.card),
                    ]
                ),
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
        let [ambush_viper] = game.player(p1).cards_in(HAND).exactly::<1>(AMBUSH_VIPER)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *ambush_viper,
                caster: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Cast>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Cast>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                legality::DatalogLegality::compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    expected(),
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            assert!(
                !derived.contains(
                    &legality::DatalogLegality::VIOLATES,
                    &[
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(ambush_viper.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::TIMING.card),
                    ]
                ),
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
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Cast {
                spell: *divination,
                caster: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Cast>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Cast>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                legality::DatalogLegality::compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    expected(),
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            assert!(
                !derived.contains(
                    &legality::DatalogLegality::VIOLATES,
                    &[
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(divination.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::TIMING.card),
                    ]
                ),
                "Leyline of Anticipation waives TIMING on an opponent's turn"
            );
        })
        .unwrap();
        let _ = p2;
        Ok(())
    }
}
