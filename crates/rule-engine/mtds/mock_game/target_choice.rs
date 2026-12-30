use bevy::ecs::system::RunSystemOnce;
use std::collections::BTreeSet;

use crate::CHOOSE_TARGETS;
use crate::actions;
use crate::datalog;
use crate::rules;
use crate::testing;

pub fn target_choice(game: &mut testing::MockGame) -> Option<testing::ExpectedTargets> {
    let pending = game.app.world().get_resource::<actions::PendingChoice>()?.as_ref()?.clone();
    let actions::Choice::Pick(choice) = pending else {
        return None;
    };
    if choice.id != CHOOSE_TARGETS {
        return None;
    }
    let legal = match &choice.among {
        actions::Candidates::Fixed(set) => set.clone(),
        actions::Candidates::Checked { candidates, .. } => candidates.clone(),
        actions::Candidates::Matching { .. } => {
            let matching = choice.clone();
            game.app
                .world_mut()
                .run_system_once(move |answers: datalog::Answers| {
                    datalog::Solver::pick_candidates(&answers, &matching, matching.player)
                        .unwrap_or_default()
                        .into_iter()
                        .filter(|(_, legality)| *legality == rules::Legality::Legal)
                        .map(|(entity, _)| entity)
                        .collect::<BTreeSet<_>>()
                })
                .unwrap_or_default()
        }
    };
    Some(testing::ExpectedTargets {
        count: choice.count.max,
        legal,
    })
}

#[cfg(test)]
mod tests {
    use crate::testing::*;

    use super::target_choice;

    #[test]
    fn test_usage() {
        let (mut game, _) = MockGame::new([P1, P2]);
        assert!(target_choice(&mut game).is_none());
    }
}
