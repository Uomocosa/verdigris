use bevy::prelude::Entity;

use crate::actions;
use crate::testing;

pub fn act_checked(
    game: &mut testing::MockGame,
    index: usize,
    step: &testing::PlayStep,
    player: Entity,
    action: actions::Action,
) -> Result<(), testing::PlayError> {
    let before = game.rejection_count();
    game.act(player, action)?;
    if game.rejection_count() > before
        && let Some(rejection) = game.last_rejection().cloned()
    {
        return Err(testing::PlayError::Rejected {
            index,
            step: step.clone(),
            rejection,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::actions;
    use crate::testing;
    use crate::testing::*;

    use super::act_checked;

    #[test]
    fn test_usage() {
        let (mut game, [p1, ..]) = MockGame::new([P1, P2]);
        let step = testing::PlayStep::Act(*p1, actions::Action::PassPriority);
        act_checked(&mut game, 0, &step, *p1, actions::Action::PassPriority).unwrap();
        assert!(game.last_rejection().is_none());
    }
}
