use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// 729.2.
///
/// To merge an object with a permanent, place that object on top of or under that permanent.
/// That permanent becomes a merged permanent represented by the card or copy that represented
/// that object in addition to any other components that were representing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Merge {
    /// The permanent the object merges with; it stays the same object (729.2c).
    #[arg]
    pub permanent: Entity,
    /// The object merging with the permanent.
    #[arg]
    pub object: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Merge {
    const ID: terms::EventId = terms::EventId("729.2/merge");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Merge;

    #[test]
    fn test_usage() {
        let permanent = Entity::PLACEHOLDER;
        let object = Entity::PLACEHOLDER;
        let merge = Merge {
            permanent,
            object,
            cause: terms::EventId("702.140c/merge"),
        };
        assert_eq!(
            merge.arg(Merge::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            merge.arg(Merge::OBJECT),
            Some(logic::ArgValue::Entity(object))
        );
        assert_eq!(Merge::ID, terms::EventId("729.2/merge"));
        assert_eq!(Merge::HOLDER, terms::ArgRef::Arg(Merge::PERMANENT));
        assert_eq!(
            Merge::args(),
            &[Merge::PERMANENT, Merge::OBJECT, Merge::CAUSE],
            "729.2: the permanent and the object that merges with it"
        );
    }
}
