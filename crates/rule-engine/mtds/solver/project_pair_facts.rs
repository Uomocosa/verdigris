use frogmyr::Facts;

use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;

pub fn project_pair_facts(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
    facts: &mut Facts,
    modifications: &rules::ModificationsCache<'_, '_, '_>,
) {
    let players_in_game = answers.rules.players_in_game(rules::Players::All, Some(viewer));
    let holders = datalog::Solver::rule_change_holders(&answers.rules, modifications);
    let play_holders = holders.for_event::<events::Play>();
    let cast_holders = holders.for_event::<events::Cast>();
    let attack_holders = holders.for_event::<events::Attack>();
    let activate_holders = holders.for_event::<events::Activate>();
    let mut pairs_run = 0_u64;
    let mut pairs_skipped = 0_u64;
    for entity in datalog::Solver::visible_entities(&answers.rules, viewer) {
        for player in &players_in_game {
            let (run, skipped) = datalog::Solver::pair_facts(
                &answers.rules,
                modifications,
                facts,
                entity,
                *player,
                &play_holders,
                &cast_holders,
                &attack_holders,
                &activate_holders,
            );
            pairs_run = pairs_run.saturating_add(run);
            pairs_skipped = pairs_skipped.saturating_add(skipped);
        }
    }
    bevy::log::debug!(
        target: "verdigris::datalog::projection",
        play_holders = play_holders.len(),
        cast_holders = cast_holders.len(),
        attack_holders = attack_holders.len(),
        activate_holders = activate_holders.len(),
        pairs_run,
        pairs_skipped,
        "project_pair_facts"
    );
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::datalog;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use frogmyr::Value;

    use super::project_pair_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [_forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let mut facts = frogmyr::Facts::default();
            project_pair_facts(
                answers,
                players::PlayerId(*p1),
                &mut facts,
                &rules::ModificationsCache::new(&answers.rules),
            );
            assert!(facts.contains(
                &datalog::Solver::LAND_PLAY_AVAILABLE,
                &[Value::Entity(players::PlayerId(*p1).to_bits())]
            ));
        })
        .unwrap();
        Ok(())
    }
}
