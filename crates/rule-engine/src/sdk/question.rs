use atomic_delegate_macros::atomic_delegates;

use crate::sdk;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub count: u32,
    pub among: Vec<sdk::CardId>,
}

#[atomic_delegates]
impl Question {
    #[must_use]
    pub const fn choose(count: u32) -> Self {}
}

#[atomic_delegates]
impl Question {
    #[must_use]
    pub fn among(&self, cards: &[sdk::CardId]) -> Self {}
}

#[cfg(test)]
mod tests {
    use crate::sdk::{CardId, Question};

    #[test]
    fn test_usage() {
        let question = Question::choose(1).among(&[CardId(1), CardId(2)]);
        assert_eq!(question.count, 1);
        assert_eq!(question.among, vec![CardId(1), CardId(2)]);
    }
}
