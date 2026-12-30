use magic_vocabulary::terms;

use crate::stack;

pub fn count(made: &stack::EnteringChoicesMade, id: terms::KeywordId, instance: u32) -> u32 {
    made.made
        .iter()
        .filter(|item| {
            item.id == id && (instance == terms::ANY_INSTANCE || item.instance == instance)
        })
        .map(|item| item.count)
        .sum()
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::terms;

    use crate::stack::{EnteringChoicesMade, EnteringChoicesMadeItem};

    use super::count;

    #[test]
    fn test_usage() {
        let devour = terms::KeywordId("702.82/devour");
        let tribute = terms::KeywordId("702.104/tribute");
        let made = EnteringChoicesMade {
            made: vec![
                EnteringChoicesMadeItem {
                    id: devour,
                    instance: 0,
                    count: 2,
                },
                EnteringChoicesMadeItem {
                    id: tribute,
                    instance: 0,
                    count: 1,
                },
            ],
        };
        assert_eq!(count(&made, devour, 0), 2);
        assert_eq!(count(&made, devour, terms::ANY_INSTANCE), 2);
        assert_eq!(count(&made, tribute, 1), 0);
        assert_eq!(count(&made, tribute, 0), 1);
    }
}
