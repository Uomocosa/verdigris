use crate::rules;

pub fn eval_activation_condition(_rules: &rules::Rules, condition: &rules::Condition) -> bool {
    bevy::log::debug!(target: "verdigris::602.2", "D1-C1: activation condition not evaluated yet");
    let _ = condition;
    false
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::rules;
    use crate::testing::*;

    use super::eval_activation_condition;

    #[test]
    fn test_usage() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1, P2]);
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let is_mana = rules::Condition::ActivationIsManaAbility(rules::ArgId("ability"));
                assert!(!eval_activation_condition(&answers, &is_mana));
            })
            .unwrap();
    }
}
