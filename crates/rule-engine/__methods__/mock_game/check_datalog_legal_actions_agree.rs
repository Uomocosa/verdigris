use crate::ORDER_TRIGGERS;
use crate::actions;
use crate::legality;
use crate::players;
use crate::testing;

pub fn check_datalog_legal_actions_agree(game: &mut testing::MockGame) -> testing::TestResult {
    let cloned = (**game.app.world().resource::<actions::PendingChoice>()).clone();
    if matches!(&cloned, Some(actions::Choice::Pick(pick)) if pick.id == ORDER_TRIGGERS) {
        return Ok(());
    }
    let Some(result) = game
        .read_rules(|answers, legal| {
            let viewers: Vec<players::PlayerId> = legal.player.map_or_else(
                || {
                    answers
                        .entities
                        .iter()
                        .filter(|entity| entity.get::<players::Player>().is_some())
                        .map(|entity| players::PlayerId(entity.id()))
                        .collect()
                },
                |player| vec![player],
            );
            let mut disagreements: Vec<String> = Vec::new();
            for viewer in viewers {
                let datalog = match &cloned {
                    Some(actions::Choice::Pick(pick)) => {
                        let candidates = match legality::DatalogLegality::pick_candidates(
                            answers, pick, pick.player,
                        ) {
                            Ok(candidates) => candidates,
                            Err(error) => {
                                disagreements.push(format!("pick {:?}: {error:?}", pick.id));
                                continue;
                            }
                        };
                        actions::LegalActions {
                            player: Some(pick.player),
                            actions: candidates
                                .into_iter()
                                .map(|(entity, legality)| {
                                    (actions::Action::Choose(vec![entity]), legality)
                                })
                                .collect(),
                            attackers: Vec::new(),
                            blocks: Vec::new(),
                        }
                    }
                    _ => match legality::DatalogLegality::legal_actions(answers, viewer) {
                        Ok(datalog) => datalog,
                        Err(error) => {
                            disagreements.push(format!(
                                "{viewer:?}: Datalog legal_actions error={error:?}"
                            ));
                            continue;
                        }
                    },
                };
                if legal.player.is_none() {
                    if datalog != actions::LegalActions::default() {
                        disagreements.push(format!(
                            "actions for {viewer:?}: expected empty, datalog={datalog:?}"
                        ));
                    }
                    continue;
                }
                let mut datalog_actions = datalog.actions.clone();
                let mut rules_actions = legal.actions.clone();
                datalog_actions.sort_by_key(|entry| format!("{entry:?}"));
                rules_actions.sort_by_key(|entry| format!("{entry:?}"));
                if datalog_actions != rules_actions {
                    disagreements.push(format!(
                        "actions for {viewer:?}: datalog={datalog_actions:?}, rules={rules_actions:?}"
                    ));
                }
                let mut datalog_attackers = datalog.attackers.clone();
                let mut rules_attackers = legal.attackers.clone();
                datalog_attackers.sort_by_key(|entry| format!("{entry:?}"));
                rules_attackers.sort_by_key(|entry| format!("{entry:?}"));
                if datalog_attackers != rules_attackers {
                    disagreements.push(format!(
                        "attackers for {viewer:?}: datalog={datalog_attackers:?}, rules={rules_attackers:?}"
                    ));
                }
                let mut datalog_blocks = datalog.blocks.clone();
                let mut rules_blocks = legal.blocks.clone();
                datalog_blocks.sort_by_key(|entry| format!("{entry:?}"));
                rules_blocks.sort_by_key(|entry| format!("{entry:?}"));
                if datalog_blocks != rules_blocks {
                    disagreements.push(format!(
                        "blocks for {viewer:?}: datalog={datalog_blocks:?}, rules={rules_blocks:?}"
                    ));
                }
            }
            Some(disagreements.is_empty().then_some(()).ok_or_else(|| {
                testing::TestError::OracleDisagreement(disagreements.join("\n"))
            }))
        })
        .flatten()
    else {
        return Ok(());
    };
    result
}

// no test_usage necessary
