use crate::legality;
use crate::rules;

pub fn source_scope(
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    change_holder: &rules::ArgRef,
) -> Option<legality::SourceScope> {
    if *change_holder == *card {
        return Some(legality::SourceScope::Card);
    }
    if *change_holder == *holder {
        return Some(legality::SourceScope::Holder);
    }
    match change_holder {
        rules::ArgRef::ControllerOf(id) | rules::ArgRef::OwnerOf(id)
            if rules::ArgRef::Arg(*id) == *card =>
        {
            if matches!(change_holder, rules::ArgRef::ControllerOf(_)) {
                Some(legality::SourceScope::Controller)
            } else {
                Some(legality::SourceScope::Owner)
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::legality;
    use crate::rules;

    use super::source_scope;

    #[test]
    fn test_usage() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        assert_eq!(
            source_scope(&card, &holder, &card),
            Some(legality::SourceScope::Card)
        );
        assert_eq!(
            source_scope(&card, &holder, &holder),
            Some(legality::SourceScope::Holder)
        );
        assert_eq!(
            source_scope(
                &card,
                &holder,
                &rules::ArgRef::ControllerOf(events::Play::CARD)
            ),
            Some(legality::SourceScope::Controller)
        );
        assert_eq!(
            source_scope(&card, &holder, &rules::ArgRef::OwnerOf(events::Play::CARD)),
            Some(legality::SourceScope::Owner)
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
