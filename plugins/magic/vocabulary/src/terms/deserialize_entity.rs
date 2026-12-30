use bevy::prelude::Entity;
use std::cell::{Cell, RefCell};

thread_local! {
    static REAL_ENTITIES_REFUSED: Cell<bool> = const { Cell::new(false) };
    static REFUSAL_NOTE: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Run `work` refusing every real entity read in it.
///
/// `Entity::PLACEHOLDER` is not a real entity: card data legitimately holds
/// it (cipher's encoded card, 702.62a's `until_you_lose_control` payload),
/// so it still reads.
pub fn refusing_real_entities<T>(work: impl FnOnce() -> T) -> T {
    REFUSAL_NOTE.with(|note| note.borrow_mut().take());
    let previous = REAL_ENTITIES_REFUSED.with(Cell::get);
    REAL_ENTITIES_REFUSED.with(|refused| refused.set(true));
    let result = work();
    REAL_ENTITIES_REFUSED.with(|refused| refused.set(previous));
    result
}

/// Why the last read inside `refusing_real_entities` was refused, if it was.
///
/// A format like postcard's turns a refusal's own message into a generic
/// deserialization error, so the reading host asks here instead.
#[must_use]
pub fn refusal_note() -> Option<String> {
    REFUSAL_NOTE.with(|note| note.borrow().clone())
}

pub(crate) fn note_real_entity_refused(bits: u64) {
    REFUSAL_NOTE.with(|note| {
        let mut note = note.borrow_mut();
        if note.is_none() {
            *note = Some(format!(
                "card data named a real entity ({bits}); real entities are refused while reading plugin cards"
            ));
        }
    });
}

pub(crate) fn real_entity_refused(bits: u64) -> bool {
    REAL_ENTITIES_REFUSED.with(Cell::get) && bits != Entity::PLACEHOLDER.to_bits()
}

pub fn deserialize_entity<'de, D>(deserializer: D) -> Result<Entity, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let bits = <u64 as serde::Deserialize>::deserialize(deserializer)?;
    if real_entity_refused(bits) {
        note_real_entity_refused(bits);
        return Err(serde::de::Error::custom(format!(
            "card data named a real entity ({bits}); real entities are refused while reading plugin cards"
        )));
    }
    Entity::try_from_bits(bits).ok_or_else(|| serde::de::Error::custom("invalid entity"))
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use super::{
        note_real_entity_refused, real_entity_refused, refusal_note, refusing_real_entities,
    };

    #[test]
    fn test_usage() {
        let real_bits = Entity::from_bits(7).to_bits();
        assert!(
            !real_entity_refused(real_bits),
            "outside the scope nothing is refused"
        );
        let (real, placeholder) = refusing_real_entities(|| {
            (
                real_entity_refused(real_bits),
                real_entity_refused(Entity::PLACEHOLDER.to_bits()),
            )
        });
        assert!(real, "a real entity is refused inside the scope");
        assert!(
            !placeholder,
            "the placeholder names nobody, so it is not refused"
        );
        assert!(
            !real_entity_refused(real_bits),
            "the scope ends with the work"
        );
        let nested =
            refusing_real_entities(|| refusing_real_entities(|| real_entity_refused(real_bits)));
        assert!(nested, "a nested scope still refuses");
        assert!(!real_entity_refused(real_bits), "and still ends cleanly");
        assert_eq!(refusal_note(), None, "no refusal, no note");
        refusing_real_entities(|| note_real_entity_refused(real_bits));
        assert!(
            refusal_note().is_some_and(|note| note.contains("real entity")),
            "a refusal leaves a note for the host: {:?}",
            refusal_note()
        );
    }
}
