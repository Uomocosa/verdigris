use crate::sdk::{CardId, GameView, PlayerId, Question, Waiting};

pub fn ask(view: &GameView, player: PlayerId, question: &Question) -> Result<CardId, Waiting> {
    for answer in &view.answers {
        let same_cards = answer.among.len() == question.among.len()
            && question.among.iter().all(|card| answer.among.contains(card));
        if answer.player == player && same_cards {
            return Ok(answer.chosen);
        }
    }
    Err(Waiting {
        player,
        count: question.count,
        among: question.among.clone(),
    })
}

#[cfg(test)]
mod tests {
    use crate::sdk::{Answer, CardId, GameView, PlayerId, Question};

    use super::ask;

    #[test]
    fn test_usage() {
        let view = GameView {
            zones: Vec::new(),
            permanents: Vec::new(),
            answers: vec![Answer {
                player: PlayerId(1),
                among: vec![CardId(2)],
                chosen: CardId(2),
            }],
        };
        let question = Question::choose(1).among(&[CardId(1), CardId(2)]);
        assert!(ask(&view, PlayerId(1), &question).is_err());
        let matching = Question::choose(1).among(&[CardId(2)]);
        assert_eq!(ask(&view, PlayerId(1), &matching), Ok(CardId(2)));
    }
}
