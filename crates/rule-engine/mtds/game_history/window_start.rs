use crate::history;
use crate::rules;

pub fn window_start(
    history: &history::GameHistory,
    window: rules::Window,
    now: history::Now,
) -> u32 {
    match window {
        rules::Window::ThisTurn | rules::Window::Ever => 0,
        rules::Window::ThisCombat => history.combat_start_seq,
        rules::Window::SinceBeginningOfYourLast(step) => {
            let is_in_that_step_now = now.step == Some(step) && now.active == now.you;
            history
                .step_starts
                .iter()
                .rev()
                .filter(|start| start.step == step && now.you == Some(start.active))
                .find(|start| !(is_in_that_step_now && start.turn == now.turn))
                .map_or(0, |start| start.seq)
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::history;
    use crate::rules;

    use super::window_start;

    #[test]
    fn test_usage() {
        let history = history::GameHistory {
            combat_start_seq: 5,
            ..history::GameHistory::default()
        };
        let now = history::Now {
            you: None,
            active: None,
            step: None,
            turn: 1,
        };
        assert_eq!(window_start(&history, rules::Window::ThisCombat, now), 5);
    }
}
