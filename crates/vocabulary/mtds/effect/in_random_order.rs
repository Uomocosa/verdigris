use crate::logic;
use crate::terms;

pub const fn in_random_order(effect: logic::Effect) -> logic::Effect {
    let mut effect = effect;
    if let terms::EffectKind::PutObjects { random_order, .. } = &mut effect.kind {
        *random_order = true;
    }
    effect
}

#[cfg(test)]
mod tests {
    use crate::LIBRARY;
    use crate::card_text;
    use crate::logic::{Looked, PutObject};
    use crate::terms;

    use super::in_random_order;

    #[test]
    fn test_usage() {
        let bottom = in_random_order(
            card_text::put(PutObject::Arg(Looked.rest()))
                .on_bottom_of(LIBRARY.of(terms::arg_ref::YOU)),
        );
        assert_eq!(
            bottom.kind,
            terms::EffectKind::PutObjects {
                objects: terms::ArgRef::LookedRest,
                zone: LIBRARY.of(terms::arg_ref::YOU).into(),
                random_order: true,
                position: terms::LibraryPosition::Bottom,
            }
        );
        let plain = card_text::put(PutObject::Arg(Looked.rest()))
            .on_bottom_of(LIBRARY.of(terms::arg_ref::YOU));
        assert_eq!(
            plain.kind,
            terms::EffectKind::PutObjects {
                objects: terms::ArgRef::LookedRest,
                zone: LIBRARY.of(terms::arg_ref::YOU).into(),
                random_order: false,
                position: terms::LibraryPosition::Bottom,
            }
        );
    }
}
