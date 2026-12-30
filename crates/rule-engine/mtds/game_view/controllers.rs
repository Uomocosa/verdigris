use crate::sdk::{GameView, PlayerId};

pub fn controllers(view: &GameView) -> Vec<PlayerId> {
    let mut players: Vec<PlayerId> = Vec::new();
    for permanent in &view.permanents {
        if !players.contains(&permanent.controller) {
            players.push(permanent.controller);
        }
    }
    players
}

#[cfg(test)]
mod tests {
    use crate::sdk::{CardId, GameView, PermanentInfo, PlayerId};

    use super::controllers;

    #[test]
    fn test_usage() {
        let mut info = PermanentInfo {
            card: CardId(1),
            controller: PlayerId(1),
            name: String::from("Grizzly Bears"),
            legendary: false,
        };
        let view = GameView {
            zones: Vec::new(),
            permanents: vec![info.clone(), info.clone()],
            answers: Vec::new(),
        };
        assert_eq!(controllers(&view), vec![PlayerId(1)]);
        info.controller = PlayerId(2);
        let view = GameView {
            permanents: vec![info],
            ..view
        };
        assert_eq!(controllers(&view), vec![PlayerId(2)]);
    }
}
