use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

pub fn becoming(effect: logic::Effect, designation: terms::Designation) -> logic::Effect {
    let mark = card_text::becomes(designation).object_from(terms::ArgRef::NewObjectIn {
        object: events::MoveToZone::OBJECT,
        zone: events::MoveToZone::TO,
    });
    let mark = match effect.then {
        Some(follow_up) => mark & *follow_up,
        None => mark,
    };
    logic::Effect {
        then: Some(Box::new(mark)),
        ..effect
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text;
    use crate::terms;

    use super::becoming;

    #[test]
    fn test_usage() {
        let designation = terms::Designation("test/becoming");
        let exiled = becoming(card_text::exile(THIS).into(), designation);
        assert_eq!(exiled.kind, terms::EffectKind::Exile);
        let mark = exiled.then.expect("the becoming mark is the follow-up");
        assert_eq!(mark.kind, terms::EffectKind::BecomeDesignation(designation));
    }
}
