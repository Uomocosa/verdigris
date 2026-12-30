use crate::sdk::{CardId, Question};

pub fn among(question: &Question, cards: &[CardId]) -> Question {
    Question {
        count: question.count,
        among: cards.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use crate::sdk::{CardId, Question};

    use super::among;

    #[test]
    fn test_usage() {
        let question = among(&Question::choose(1), &[CardId(1)]);
        assert_eq!(question.among, vec![CardId(1)]);
    }
}
