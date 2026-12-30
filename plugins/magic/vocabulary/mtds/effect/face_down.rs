use crate::FACE_DOWN;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

pub fn face_down(effect: logic::Effect) -> logic::Effect {
    let mark = card_text::becomes(FACE_DOWN).object_from(terms::ArgRef::NewObjectIn {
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
    use crate::FACE_DOWN;
    use crate::THIS;
    use crate::card_text;
    use crate::terms;

    use super::face_down;

    #[test]
    fn test_usage() {
        let exiled = face_down(card_text::exile(THIS).into());
        assert_eq!(exiled.kind, terms::EffectKind::Exile);
        let mark = exiled.then.expect("406.3: the face-down mark is the follow-up");
        assert_eq!(mark.kind, terms::EffectKind::BecomeDesignation(FACE_DOWN));
    }
}
