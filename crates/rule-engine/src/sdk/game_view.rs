use atomic_delegate_macros::atomic_delegates;

use crate::sdk;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameView {
    pub zones: Vec<sdk::ZoneCards>,
    pub permanents: Vec<sdk::PermanentInfo>,
    pub answers: Vec<sdk::Answer>,
}

#[atomic_delegates]
impl GameView {
    #[must_use]
    pub fn library(&self, player: sdk::PlayerId) -> Vec<sdk::CardId> {}

    #[must_use]
    pub fn controllers(&self) -> Vec<sdk::PlayerId> {}

    pub fn ask(
        &self,
        player: sdk::PlayerId,
        question: &sdk::Question,
    ) -> Result<sdk::CardId, sdk::Waiting> {
    }
}

#[rustfmt::skip]
impl GameView {
    #[must_use]
    pub fn permanents_of(&self, player: sdk::PlayerId) -> Vec<sdk::PermanentInfo> { self.permanents.iter().filter(|permanent| permanent.controller == player).cloned().collect() }
}

#[cfg(test)]
mod tests {
    use crate::sdk::{
        Answer, CardId, GameView, PermanentInfo, PlayerId, Question, ZoneCards, ZoneKind,
    };

    #[test]
    fn test_usage() {
        let view = GameView {
            zones: vec![ZoneCards {
                owner: Some(PlayerId(1)),
                kind: ZoneKind::Library,
                cards: vec![CardId(10), CardId(11)],
            }],
            permanents: vec![PermanentInfo {
                card: CardId(10),
                controller: PlayerId(1),
                name: String::from("Grizzly Bears"),
                legendary: false,
            }],
            answers: Vec::new(),
        };
        assert_eq!(view.library(PlayerId(1)), vec![CardId(10), CardId(11)]);
        assert_eq!(view.permanents_of(PlayerId(1)).len(), 1);
        assert_eq!(view.controllers(), vec![PlayerId(1)]);
        let question = Question::choose(1).among(&[CardId(10), CardId(11)]);
        assert!(view.ask(PlayerId(1), &question).is_err());
        let answered = GameView {
            answers: vec![Answer {
                player: PlayerId(1),
                among: vec![CardId(11), CardId(10)],
                chosen: CardId(11),
            }],
            ..view
        };
        assert_eq!(answered.ask(PlayerId(1), &question), Ok(CardId(11)));
    }
}
