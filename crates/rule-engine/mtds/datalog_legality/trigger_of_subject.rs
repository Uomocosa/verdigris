use crate::events;
use crate::rules;

pub fn trigger_of_subject(reference: &rules::ArgRef) -> Option<&'static str> {
    use crate::legality::DatalogLegality as L;

    match reference {
        rules::ArgRef::Arg(id) if *id == events::Cast::SPELL => Some(L::SPELL_VAR),
        rules::ArgRef::Arg(id) if *id == events::Cast::CASTER => Some(L::CASTER_VAR),
        rules::ArgRef::Arg(id) if *id == events::Attack::ATTACKER => Some(L::ATTACKER_VAR),
        rules::ArgRef::Arg(id) if *id == events::Attack::PLAYER => Some(L::ATTACKED_PLAYER_VAR),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::rules;

    use super::trigger_of_subject;

    #[test]
    fn test_usage() {
        use crate::legality::DatalogLegality as L;

        assert_eq!(
            trigger_of_subject(&rules::ArgRef::Arg(events::Cast::SPELL)),
            Some(L::SPELL_VAR)
        );
        assert_eq!(
            trigger_of_subject(&rules::ArgRef::Arg(events::Cast::CASTER)),
            Some(L::CASTER_VAR)
        );
        assert_eq!(
            trigger_of_subject(&rules::ArgRef::ControllerOf(events::Cast::SPELL)),
            None
        );
        assert_eq!(
            trigger_of_subject(&rules::ArgRef::Arg(events::Attack::ATTACKER)),
            Some(L::ATTACKER_VAR)
        );
        assert_eq!(
            trigger_of_subject(&rules::ArgRef::Arg(events::Attack::PLAYER)),
            Some(L::ATTACKED_PLAYER_VAR)
        );
    }
}
