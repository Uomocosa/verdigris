use bevy::prelude::Entity;

use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::effects;
use crate::rules;

pub fn compile_card<E: DatalogEvent>(
    answers: &rules::Rules,
    source: Entity,
    modifications: &[effects::Modification],
) -> Result<datalog::CompiledCardRules, datalog::TranslationError> {
    let (card, holder) = (E::X.arg, E::Y.arg);
    let Some(candidate) =
        datalog::Solver::candidate_for::<E>().into_iter().next().map(|rule| rule.head)
    else {
        return Ok(datalog::CompiledCardRules {
            event: *E::ID,
            rules: Vec::new(),
            holds_used: 0,
            inputs: Vec::new(),
        });
    };
    let mut compiled_rules = Vec::new();
    let mut next_hold: usize = 0;
    let mut inputs = Vec::new();
    let mut restriction_ids = Vec::new();
    datalog::Solver::compile_card_restrictions::<E>(
        answers,
        source,
        modifications,
        &card,
        &holder,
        &candidate,
        &mut compiled_rules,
        &mut next_hold,
        &mut inputs,
        &mut restriction_ids,
    )?;
    datalog::Solver::compile_card_waivers::<E>(
        answers,
        source,
        modifications,
        &card,
        &holder,
        &candidate,
        restriction_ids,
        &mut compiled_rules,
        &mut next_hold,
        &mut inputs,
    )?;
    Ok(datalog::CompiledCardRules {
        event: *E::ID,
        rules: compiled_rules,
        holds_used: next_hold,
        inputs,
    })
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::datalog::assert_datalog::assert_datalog;
    use crate::datalog::relations::*;
    use crate::events;
    use crate::events::Attack;
    use crate::events::BecomeTarget;
    use crate::events::DeclareBlocker;
    use crate::events::Destroy;
    use crate::rules::prelude::*;
    use crate::testing::ALL_CARDS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use crate::testing::WIND_DRAKE;
    use vocabulary::keywords::{defender, fear, flying, hexproof, indestructible, shadow, shroud};
    use vocabulary::logic::event::Event;

    use super::compile_card;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([WIND_DRAKE]), P2]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE).unwrap();
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let blocking = compile_card::<events::DeclareBlocker>(
                &answers.rules,
                *drake,
                &answers.rules.mods(*drake),
            )
            .unwrap();
            assert_eq!(blocking.event, *events::DeclareBlocker::ID);
            assert!(
                blocking.rules.iter().any(|rule| *rule.head.rel == "violates"),
                "the drake's flying is the only card restriction on this pair"
            );
            assert!(blocking.holds_used > 0);
            let play =
                compile_card::<events::Play>(&answers.rules, *drake, &answers.rules.mods(*drake))
                    .unwrap();
            assert_eq!(play.rules, Vec::<frogmyr::Rule>::new());
            assert_eq!(play.holds_used, 0);
        })
        .unwrap();
        for card in ALL_CARDS {
            let (mut game, _) = MockGame::new([P1.battlefield([*card]), P2]);
            game.pass_priority()?;
            game.read_rules(|answers, _legal| {
                let sources: Vec<_> =
                    answers.rules.entities.iter().map(|entity| entity.id()).collect();
                for source in sources {
                    let modifications = answers.rules.mods(source);
                    compile_card::<events::Play>(&answers.rules, source, &modifications)
                        .unwrap_or_else(|error| panic!("card {} Play: {error:?}", card.name));
                    compile_card::<events::Cast>(&answers.rules, source, &modifications)
                        .unwrap_or_else(|error| panic!("card {} Cast: {error:?}", card.name));
                    compile_card::<events::Attack>(&answers.rules, source, &modifications)
                        .unwrap_or_else(|error| panic!("card {} Attack: {error:?}", card.name));
                    compile_card::<events::DeclareBlocker>(&answers.rules, source, &modifications)
                        .unwrap_or_else(|error| {
                            panic!("card {} DeclareBlocker: {error:?}", card.name)
                        });
                }
            })
            .unwrap();
        }
        Ok(())
    }

    const HEXPROOF: &str = "702.11/hexproof";
    const INDESTRUCTIBLE: &str = "702.12/indestructible";
    const SHROUD: &str = "702.18/shroud";
    const SHADOW: &str = "702.28/shadow";
    const DEFENDER: &str = "702.3/defender";
    const FLYING: &str = "702.9/flying";
    const REACH: &str = "702.17/reach";
    const ON_BATTLEFIELD: &str = "on_battlefield";
    const CREATURE: &str = "Creature";
    const ARTIFACT: &str = "Artifact";
    const BLACK: &str = "Black";
    const FEAR: &str = "702.36/fear";

    #[test]
    fn hexproof_translation_matches_the_rule() {
        let expected = rules![
            violates(BecomeTarget::ID, X, Y, hexproof::CANT_BE_TARGETED)
                <- candidate(BecomeTarget::ID, X, Y), has_keyword(X, HEXPROOF),
                   !holds_0(X, Y), !controller(Y, X),
                   !waived(BecomeTarget::ID, X, Y, hexproof::CANT_BE_TARGETED);
            holds_0(X, Y) <- controller(X, W), controller(Y, W)
        ];
        assert_datalog!(keyword: hexproof().id, hexproof::hexproof().abilities(), expected);
    }

    #[test]
    fn indestructible_translation_matches_the_rule() {
        let expected = rules![
            violates(Destroy::ID, X, Y, indestructible::CANT_BE_DESTROYED)
                <- candidate(Destroy::ID, X, Y), has_keyword(X, INDESTRUCTIBLE),
                   !waived(Destroy::ID, X, Y, indestructible::CANT_BE_DESTROYED)
        ];
        assert_datalog!(
            keyword: indestructible().id,
            indestructible::indestructible().abilities(),
            expected
        );
    }

    #[test]
    fn shroud_translation_matches_the_rule() {
        let expected = rules![
            violates(BecomeTarget::ID, X, Y, shroud::CANT_BE_TARGETED)
                <- candidate(BecomeTarget::ID, X, Y), has_keyword(X, SHROUD),
                   !waived(BecomeTarget::ID, X, Y, shroud::CANT_BE_TARGETED)
        ];
        assert_datalog!(
            keyword: shroud().id,
            shroud::shroud().abilities(),
            expected
        );
    }

    #[test]
    fn shadow_translation_matches_the_rule() {
        let expected = rules![
            violates(DeclareBlocker::ID, X, Y, shadow::CANT_BE_BLOCKED_WITHOUT_SHADOW)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, SHADOW),
                   has(X, ON_BATTLEFIELD), card_type(X, CREATURE), !has_keyword(X, SHADOW),
                   !waived(DeclareBlocker::ID, X, Y, shadow::CANT_BE_BLOCKED_WITHOUT_SHADOW);
            violates(DeclareBlocker::ID, X, Y, shadow::CANT_BLOCK_WITHOUT_SHADOW)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(X, SHADOW),
                   has(Y, ON_BATTLEFIELD), card_type(Y, CREATURE), !has_keyword(Y, SHADOW),
                   !waived(DeclareBlocker::ID, X, Y, shadow::CANT_BLOCK_WITHOUT_SHADOW)
        ];
        assert_datalog!(
            keyword: shadow().id,
            shadow::shadow().abilities(),
            expected
        );
    }

    #[test]
    fn defender_translation_matches_the_rule() {
        let expected = rules![
            violates(Attack::ID, X, Y, defender::CANT_ATTACK)
                <- candidate(Attack::ID, X, Y), has_keyword(X, DEFENDER),
                   !waived(Attack::ID, X, Y, defender::CANT_ATTACK)
        ];
        assert_datalog!(
            keyword: defender().id,
            defender::defender().abilities(),
            expected
        );
    }

    #[test]
    fn fear_translation_forbids_every_blocker_that_is_not_an_artifact_or_black_creature() {
        let expected = rules![
            violates(DeclareBlocker::ID, X, Y, fear::BLOCKERS)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, FEAR),
                   !has(X, ON_BATTLEFIELD),
                   !waived(DeclareBlocker::ID, X, Y, fear::BLOCKERS);
            violates(DeclareBlocker::ID, X, Y, fear::BLOCKERS)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, FEAR),
                   !card_type(X, CREATURE),
                   !waived(DeclareBlocker::ID, X, Y, fear::BLOCKERS);
            violates(DeclareBlocker::ID, X, Y, fear::BLOCKERS)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, FEAR),
                   !card_type(X, ARTIFACT), !color(X, BLACK),
                   !waived(DeclareBlocker::ID, X, Y, fear::BLOCKERS)
        ];
        assert_datalog!(keyword: fear().id, fear::fear().abilities(), expected);
    }

    #[test]
    fn flying_translation_matches_the_rule() {
        let expected = rules![
            violates(DeclareBlocker::ID, X, Y, flying::BLOCKERS)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, FLYING),
                   !has_keyword(X, FLYING), !has_keyword(X, REACH),
                   !waived(DeclareBlocker::ID, X, Y, flying::BLOCKERS);
            violates(DeclareBlocker::ID, X, Y, flying::BLOCKERS)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, FLYING),
                   !has(X, ON_BATTLEFIELD),
                   !waived(DeclareBlocker::ID, X, Y, flying::BLOCKERS);
            violates(DeclareBlocker::ID, X, Y, flying::BLOCKERS)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, FLYING),
                   !card_type(X, CREATURE),
                   !waived(DeclareBlocker::ID, X, Y, flying::BLOCKERS)
        ];
        assert_datalog!(keyword: flying().id, flying::flying().abilities(), expected);
    }
}
