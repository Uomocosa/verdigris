use crate::datalog;
use crate::rules;

pub fn source_scope(
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    change_holder: &rules::ArgRef,
) -> Option<datalog::SourceScope> {
    if *change_holder == *card {
        return Some(datalog::SourceScope::Card);
    }
    if *change_holder == *holder {
        return Some(datalog::SourceScope::Holder);
    }
    match change_holder {
        rules::ArgRef::ControllerOf(id) | rules::ArgRef::OwnerOf(id)
            if rules::ArgRef::Arg(*id) == *card =>
        {
            if matches!(change_holder, rules::ArgRef::ControllerOf(_)) {
                Some(datalog::SourceScope::Controller)
            } else {
                Some(datalog::SourceScope::Owner)
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::events;
    use crate::rules;

    use super::source_scope;

    #[test]
    fn test_usage() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        assert_eq!(
            source_scope(&card, &holder, &card),
            Some(datalog::SourceScope::Card)
        );
        assert_eq!(
            source_scope(&card, &holder, &holder),
            Some(datalog::SourceScope::Holder)
        );
        assert_eq!(
            source_scope(
                &card,
                &holder,
                &rules::ArgRef::ControllerOf(events::Play::CARD)
            ),
            Some(datalog::SourceScope::Controller)
        );
        assert_eq!(
            source_scope(&card, &holder, &rules::ArgRef::OwnerOf(events::Play::CARD)),
            Some(datalog::SourceScope::Owner)
        );
        assert_eq!(
            source_scope(&card, &holder, &rules::ArgRef::SourceOf(events::Play::CARD)),
            None
        );
        assert_eq!(
            source_scope(
                &card,
                &holder,
                &rules::ArgRef::ControllerOf(events::Play::PLAYER),
            ),
            None
        );
    }
}
