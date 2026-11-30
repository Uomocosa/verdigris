use crate::cards;
use crate::events;
use crate::rules;

#[cfg(test)]
use crate::legality;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_candidate;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_has;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_object;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_violates;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_waived;
#[cfg(test)]
use frogmyr::rules;
#[cfg(test)]
use vocabulary::rules::traits::event::Event;

#[cfg(test)]
const BLOCK: &str = events::DeclareBlocker::ID.0;
#[cfg(test)]
const CREATURE: &str = events::declare_blocker::CREATURE.card;
#[cfg(test)]
const CONTROLS: &str = events::declare_blocker::CONTROLS.card;
#[cfg(test)]
const UNTAPPED: &str = events::declare_blocker::UNTAPPED.card;
#[cfg(test)]
const IS_CREATURE: &str = legality::DatalogLegality::CREATURE;
#[cfg(test)]
const IS_ON_BATTLEFIELD: &str = legality::DatalogLegality::ON_BATTLEFIELD;
#[cfg(test)]
const IS_TAPPED: &str = legality::DatalogLegality::TAPPED;

/// 509.1a The defending player chooses which creatures they control, if any, will block. The
/// chosen creatures must be untapped and they can’t also be battles. For each of the chosen
/// creatures, the defending player chooses one creature for it to block that’s attacking that
/// player, a planeswalker they control, or a battle they protect.
///
/// # See also
///
/// 509.1b The defending player checks each creature they control to see whether it’s affected
/// by any restrictions (effects that say a creature can’t block, or that it can’t block unless
/// some condition is met). If any restrictions are being disobeyed, the declaration of
/// blockers is illegal.
///
/// 702.9b A creature with flying can’t be blocked except by creatures with flying and/or
/// reach. A creature with flying can block a creature with or without flying. (See rule 509,
/// “Declare Blockers Step,” and rule 702.17, “Reach.”)
///
/// 702.17b A creature with flying can’t be blocked except by creatures with flying and/or
/// reach. (See rule 509, “Declare Blockers Step,” and rule 702.9, “Flying.”)
///
/// # Notes
///
/// The `CONTROLS` restriction reads “creatures that they control” (509.1a) as
/// `has::<OnBattlefield>()`: a blocker controlled by another player but on the battlefield
/// is not flagged. This gap is shared with the vocabulary copy of these restrictions.
pub fn r509_1a_declare_blockers() -> Vec<rules::Restriction> {
    vec![
        events::declare_blocker::CREATURE
            .restriction(rules::has::<cards::Creature>().of(events::DeclareBlocker::BLOCKER)),
        events::declare_blocker::CONTROLS
            .restriction(rules::has::<cards::OnBattlefield>().of(events::DeclareBlocker::BLOCKER)),
        events::declare_blocker::UNTAPPED
            .restriction((!rules::has::<cards::Tapped>()).of(events::DeclareBlocker::BLOCKER)),
    ]
}

#[cfg(test)]
pub fn expected() -> Vec<frogmyr::Rule> {
    rules![
        candidate(BLOCK, C, P) <- object(C), object(P);
        violates(BLOCK, C, P, CREATURE) <- candidate(BLOCK, C, P), !has(C, IS_CREATURE), !waived(BLOCK, C, P, CREATURE);
        violates(BLOCK, C, P, CONTROLS) <- candidate(BLOCK, C, P), !has(C, IS_ON_BATTLEFIELD), !waived(BLOCK, C, P, CONTROLS);
        violates(BLOCK, C, P, UNTAPPED) <- candidate(BLOCK, C, P), has(C, IS_TAPPED), !waived(BLOCK, C, P, UNTAPPED)
    ]
}

#[cfg(test)]
mod tests {
    use frogmyr::Value;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::events;
    use crate::keywords;
    use crate::legality;
    use crate::players;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TEST_TAPPED_SENTRY;
    use crate::testing::TYPHOID_RATS;
    use crate::testing::TestResult;
    use crate::testing::WIND_DRAKE;
    use vocabulary::rules::traits::event::Event;

    use super::expected;

    #[test]
    fn translated_declare_blocker_tapped_blocker_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield_tapped([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p2);
            let event = events::DeclareBlocker {
                blocker: *bears,
                attacker: *rats,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::DeclareBlocker>();
            let (card, holder) =
                legality::DatalogLegality::event_refs::<events::DeclareBlocker>().unwrap();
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
                3,
                "one translated violates rule per DeclareBlocker restriction"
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
                        Value::Sym(*events::DeclareBlocker::ID),
                        Value::Entity(bears.to_bits()),
                        Value::Entity(rats.to_bits()),
                        Value::Sym(events::declare_blocker::UNTAPPED.card),
                    ]
                ),
                "a tapped creature cannot block"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_declare_blocker_non_creature_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([TYPHOID_RATS]), P2.battlefield([FOREST])]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [land] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p2);
            let event = events::DeclareBlocker {
                blocker: *land,
                attacker: *rats,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::DeclareBlocker>();
            let (card, holder) =
                legality::DatalogLegality::event_refs::<events::DeclareBlocker>().unwrap();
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
                        Value::Sym(*events::DeclareBlocker::ID),
                        Value::Entity(land.to_bits()),
                        Value::Entity(rats.to_bits()),
                        Value::Sym(events::declare_blocker::CREATURE.card),
                    ]
                ),
                "a non-creature permanent cannot block"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_declare_blocker_hand_card_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([TYPHOID_RATS]), P2.hand([GRIZZLY_BEARS])]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p2);
            let event = events::DeclareBlocker {
                blocker: *bears,
                attacker: *rats,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::DeclareBlocker>();
            let (card, holder) =
                legality::DatalogLegality::event_refs::<events::DeclareBlocker>().unwrap();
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
                        Value::Sym(*events::DeclareBlocker::ID),
                        Value::Entity(bears.to_bits()),
                        Value::Entity(rats.to_bits()),
                        Value::Sym(events::declare_blocker::CONTROLS.card),
                    ]
                ),
                "a card that is not on the battlefield cannot block"
            );
            assert!(
                !derived.contains(
                    &legality::DatalogLegality::VIOLATES,
                    &[
                        Value::Sym(*events::DeclareBlocker::ID),
                        Value::Entity(bears.to_bits()),
                        Value::Entity(rats.to_bits()),
                        Value::Sym(events::declare_blocker::UNTAPPED.card),
                    ]
                ),
                "an untapped card in hand passes the UNTAPPED restriction"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_declare_blocker_untapped_waiver_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield_tapped([TEST_TAPPED_SENTRY]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [sentry] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_TAPPED_SENTRY)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p2);
            let event = events::DeclareBlocker {
                blocker: *sentry,
                attacker: *rats,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::DeclareBlocker>();
            let (card, holder) =
                legality::DatalogLegality::event_refs::<events::DeclareBlocker>().unwrap();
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
                        Value::Sym(*events::DeclareBlocker::ID),
                        Value::Entity(sentry.to_bits()),
                        Value::Entity(rats.to_bits()),
                        Value::Sym(events::declare_blocker::UNTAPPED.card),
                    ]
                ),
                "a creature that waives UNTAPPED can block while tapped"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_declare_blocker_card_restrictions_still_combine() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p2);
            let event = events::DeclareBlocker {
                blocker: *bears,
                attacker: *drake,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::DeclareBlocker>();
            let (card, holder) =
                legality::DatalogLegality::event_refs::<events::DeclareBlocker>().unwrap();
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
                3,
                "one translated violates rule per DeclareBlocker restriction"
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
                        Value::Sym(*events::DeclareBlocker::ID),
                        Value::Entity(bears.to_bits()),
                        Value::Entity(drake.to_bits()),
                        Value::Sym(keywords::flying::BLOCKERS.card),
                    ]
                ),
                "a creature without flying or reach cannot block a flyer"
            );
            for id in [
                events::declare_blocker::CREATURE.card,
                events::declare_blocker::CONTROLS.card,
                events::declare_blocker::UNTAPPED.card,
            ] {
                assert!(
                    !derived.contains(
                        &legality::DatalogLegality::VIOLATES,
                        &[
                            Value::Sym(*events::DeclareBlocker::ID),
                            Value::Entity(bears.to_bits()),
                            Value::Entity(drake.to_bits()),
                            Value::Sym(id),
                        ]
                    ),
                    "an untapped creature on the battlefield passes the base restriction {id}"
                );
            }
        })
        .unwrap();
        Ok(())
    }
}
