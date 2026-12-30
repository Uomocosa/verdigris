use magic_vocabulary::terms;

use crate::stack;

pub fn record(
    made: &mut stack::EnteringChoicesMade,
    id: terms::KeywordId,
    instance: u32,
    count: u32,
) {
    for item in &mut made.made {
        if item.id == id && item.instance == instance {
            item.count = count;
            return;
        }
    }
    made.made.push(stack::EnteringChoicesMadeItem {
        id,
        instance,
        count,
    });
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::terms;

    use crate::stack::EnteringChoicesMade;

    use super::record;

    #[test]
    fn test_usage() {
        let devour = terms::KeywordId("702.82/devour");
        let mut made = EnteringChoicesMade::default();
        record(&mut made, devour, 0, 2);
        record(&mut made, devour, 0, 3);
        record(&mut made, devour, 1, 1);
        assert_eq!(
            *made,
            vec![
                crate::stack::EnteringChoicesMadeItem {
                    id: devour,
                    instance: 0,
                    count: 3,
                },
                crate::stack::EnteringChoicesMadeItem {
                    id: devour,
                    instance: 1,
                    count: 1,
                },
            ]
        );
    }
}
