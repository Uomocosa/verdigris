use vocabulary::rules::traits::event::Event;

use crate::events;
use crate::rules;

pub fn event_refs<E: Event>() -> Option<(rules::ArgRef, rules::ArgRef)> {
    if E::ID == events::Attack::ID {
        return Some((
            rules::ArgRef::Arg(events::Attack::ATTACKER),
            rules::ArgRef::Arg(events::Attack::ATTACKER),
        ));
    }
    if E::ID == events::DeclareBlocker::ID {
        return Some((
            rules::ArgRef::Arg(events::DeclareBlocker::BLOCKER),
            rules::ArgRef::Arg(events::DeclareBlocker::ATTACKER),
        ));
    }
    if E::ID == events::Sacrifice::ID {
        return Some((
            rules::ArgRef::Arg(events::Sacrifice::PERMANENT),
            rules::ArgRef::Arg(events::Sacrifice::CAUSE),
        ));
    }
    match E::args() {
        [first, second, ..] => Some((rules::ArgRef::Arg(*first), rules::ArgRef::Arg(*second))),
        [only] => Some((rules::ArgRef::Arg(*only), rules::ArgRef::Arg(*only))),
        [] => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::rules;

    use super::event_refs;

    #[test]
    fn test_usage() {
        assert_eq!(
            event_refs::<events::Attack>(),
            Some((
                rules::ArgRef::Arg(events::Attack::ATTACKER),
                rules::ArgRef::Arg(events::Attack::ATTACKER),
            ))
        );
    }
}
