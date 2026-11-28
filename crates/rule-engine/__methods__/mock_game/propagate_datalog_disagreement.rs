use crate::testing;

pub fn propagate_datalog_disagreement(
    game: &mut testing::MockGame,
) -> Result<(), testing::PlayError> {
    let disagreement = game
        .app
        .world_mut()
        .remove_resource::<testing::DatalogDisagreement>()
        .and_then(|disagreement| disagreement.as_deref().map(str::to_string));
    if let Some(disagreement) = disagreement {
        return Err(testing::PlayError::OracleDisagreement(disagreement));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::testing::*;

    use super::propagate_datalog_disagreement;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [_forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;

        propagate_datalog_disagreement(&mut game)?;

        assert!(game.player(p1).cards_in(HAND).has(FOREST));
        Ok(())
    }
}
