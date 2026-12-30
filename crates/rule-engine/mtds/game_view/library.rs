use crate::sdk::{CardId, GameView, PlayerId, ZoneKind};

pub fn library(view: &GameView, player: PlayerId) -> Vec<CardId> {
    view.zones
        .iter()
        .find(|zone| zone.owner == Some(player) && zone.kind == ZoneKind::Library)
        .map_or_else(Vec::new, |zone| zone.cards.clone())
}

#[cfg(test)]
mod tests {
    use crate::sdk::{CardId, GameView, PlayerId, ZoneCards, ZoneKind};

    use super::library;

    #[test]
    fn test_usage() {
        let view = GameView {
            zones: vec![ZoneCards {
                owner: Some(PlayerId(1)),
                kind: ZoneKind::Library,
                cards: vec![CardId(2), CardId(3)],
            }],
            permanents: Vec::new(),
            answers: Vec::new(),
        };
        assert_eq!(library(&view, PlayerId(1)), vec![CardId(2), CardId(3)]);
        assert_eq!(library(&view, PlayerId(9)), Vec::new());
    }
}
