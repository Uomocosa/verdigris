use crate::actions;
use crate::cards;
use crate::testing;
use crate::zones;

pub fn assert_legal_actions_agree(game: &mut testing::MockGame) -> testing::TestResult {
    let legal = game.app.world().resource::<actions::LegalActions>().clone();
    let Some(holder) = legal.player else {
        return Ok(());
    };
    let candidates = testing::MockGame::collect_candidates(&legal);
    let mut disagreements: Vec<String> = Vec::new();
    game.check_pick_previews(&mut disagreements);
    for (action, involved, listed) in candidates {
        let action = game.current_action(action);
        let engine = game.oracle_engine_accepts(holder, &action);
        if listed != engine {
            disagreements.push(format!(
                "{action:?} is listed {} but the engine {} it",
                if listed { "Legal" } else { "Illegal" },
                if engine { "accepts" } else { "rejects" }
            ));
            continue;
        }
        if listed {
            continue;
        }
        if !matches!(
            &action,
            actions::Action::DeclareAttackers(_)
                | actions::Action::DeclareBlockers(_)
                | actions::Action::Play(_)
                | actions::Action::TurnFaceUp(_)
        ) {
            continue;
        }
        let snapshot_of = |game: &testing::MockGame| {
            involved
                .iter()
                .map(|card| {
                    let world = game.app.world();
                    let current = game.current_entity(*card);
                    (
                        world.get::<zones::InZone>(current).copied(),
                        world.get::<cards::Controller>(current).is_some(),
                    )
                })
                .collect::<Vec<_>>()
        };
        let before = snapshot_of(game);
        let rejections_before = game.rejection_count();
        let _rejection_is_counted_below = game.act(*holder, action.clone());
        for _ in 0..48 {
            if game.rejection_count() != rejections_before && snapshot_of(game) == before {
                break;
            }
            game.app.update();
        }
        if game.rejection_count() == rejections_before {
            disagreements.push(format!(
                "{action:?} is listed Illegal but the engine accepts it"
            ));
        }
        if snapshot_of(game) != before {
            disagreements.push(format!(
                "{action:?} is listed Illegal but trying it changes state"
            ));
        }
    }
    if disagreements.is_empty() {
        Ok(())
    } else {
        Err(testing::TestError::ActionNotSent(disagreements.join("\n")))
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::testing::*;

    use super::assert_legal_actions_agree;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [_forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.app.update();

        assert_legal_actions_agree(&mut game)?;

        assert!(game.player(p1).cards_in(HAND).has(FOREST));
        Ok(())
    }
}
