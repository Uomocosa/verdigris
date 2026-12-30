use crate::events;
use crate::logic;

pub fn with_follow_up_after_move(
    moved: &events::MoveToZone,
    next: Option<Box<logic::Effect>>,
) -> events::MoveToZone {
    let Some(next) = next else {
        return moved.clone();
    };
    let Some(then) = moved.then.clone() else {
        return events::MoveToZone {
            then: Some(next),
            ..moved.clone()
        };
    };
    let mut chain = Vec::new();
    let mut current = Some(then);
    while let Some(mut effect) = current.take() {
        current = effect.then.take();
        chain.push(effect);
    }
    let mut tail = next;
    for mut effect in chain.into_iter().rev() {
        effect.then = Some(tail);
        tail = effect;
    }
    events::MoveToZone {
        then: Some(tail),
        ..moved.clone()
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::card_text;
    use crate::events;
    use crate::terms;

    use super::with_follow_up_after_move;

    #[test]
    fn test_usage() {
        let moved = events::MoveToZone {
            exiled_by: None,
            object: Entity::PLACEHOLDER,
            to: Entity::PLACEHOLDER,
            from: None,
            cause: terms::EventId("test/move"),
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: Some(Box::new(card_text::draw(1))),
        };
        let next = Box::new(card_text::draw(2));
        let appended = with_follow_up_after_move(&moved, Some(next.clone()));
        assert_eq!(
            appended.then.as_ref().and_then(|effect| effect.then.as_ref()),
            Some(&next)
        );
        let no_follow_up = events::MoveToZone {
            then: None,
            ..moved
        };
        assert_eq!(
            with_follow_up_after_move(&no_follow_up, Some(next.clone())).then,
            Some(next)
        );
    }
}
