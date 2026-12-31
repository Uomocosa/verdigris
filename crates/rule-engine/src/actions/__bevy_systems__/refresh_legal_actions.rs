use bevy::prelude::{Res, ResMut};

use crate::GameToBeDeleted;
use crate::ORDER_TRIGGERS;
use crate::actions;
use crate::datalog;
use crate::rules;

pub fn refresh_legal_actions(
    mut legal: ResMut<actions::LegalActions>,
    mut failures: ResMut<datalog::TranslationFailures>,
    pending: Res<actions::PendingChoice>,
    game: GameToBeDeleted,
    answers: datalog::Answers,
) {
    let actions::PendingChoice(choice) = pending.into_inner();
    if let Some(choice) = choice.as_ref().filter(|_| !game.is_over()) {
        match choice {
            actions::Choice::Pick(pick) if pick.id == ORDER_TRIGGERS => {
                *legal = actions::LegalActions {
                    player: Some(pick.player),
                    actions: Vec::new(),
                    attackers: Vec::new(),
                    blocks: Vec::new(),
                };
            }
            actions::Choice::Pick(pick) => {
                match datalog::Solver::pick_candidates(&answers, pick, pick.player) {
                    Ok(candidates) => {
                        *legal = actions::LegalActions {
                            player: Some(pick.player),
                            actions: candidates
                                .into_iter()
                                .map(|(entity, legality)| {
                                    (actions::Action::Choose(vec![entity]), legality)
                                })
                                .collect(),
                            attackers: Vec::new(),
                            blocks: Vec::new(),
                        };
                    }
                    Err(error) => {
                        failures.push(error);
                        *legal = actions::LegalActions {
                            player: Some(pick.player),
                            actions: Vec::new(),
                            attackers: Vec::new(),
                            blocks: Vec::new(),
                        };
                    }
                }
            }
            actions::Choice::Modes(choice) => {
                *legal = actions::LegalActions {
                    player: Some(choice.player),
                    actions: (0..choice.total)
                        .map(|mode| {
                            (
                                actions::Action::ChooseModes(vec![mode]),
                                if choice.legal.contains(&mode) {
                                    rules::Legality::Legal
                                } else {
                                    rules::Legality::Illegal(vec![rules::Why::NotMatching])
                                },
                            )
                        })
                        .collect(),
                    attackers: Vec::new(),
                    blocks: Vec::new(),
                };
            }
            actions::Choice::Number(choice) => {
                *legal = actions::LegalActions {
                    player: Some(choice.player),
                    actions: choice.choices(),
                    attackers: Vec::new(),
                    blocks: Vec::new(),
                };
            }
            actions::Choice::CombatDamage(_) | actions::Choice::Replacement(_) => {
                *legal = actions::LegalActions {
                    player: Some(choice.player()),
                    actions: Vec::new(),
                    attackers: Vec::new(),
                    blocks: Vec::new(),
                };
            }
        }
        return;
    }
    let Some(holder) = game.priority_holder().filter(|_| !game.is_over()) else {
        legal.player = None;
        legal.actions.clear();
        legal.attackers.clear();
        legal.blocks.clear();
        return;
    };
    match datalog::Solver::legal_actions(&answers, holder.id) {
        Ok(refreshed) => {
            *legal = refreshed;
        }
        Err(error) => {
            failures.push(error);
            *legal = actions::LegalActions {
                player: Some(holder.id),
                actions: vec![
                    (actions::Action::PassPriority, rules::Legality::Legal),
                    (actions::Action::Concede, rules::Legality::Legal),
                ],
                attackers: Vec::new(),
                blocks: Vec::new(),
            };
        }
    }
}
