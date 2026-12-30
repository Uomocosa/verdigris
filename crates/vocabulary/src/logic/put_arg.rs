/// What `card_text::put` may be given.
///
/// The kind of the argument decides what the put builds: a card's object (a target, a
/// selection, a role) becomes a [`logic::PutEffect`], whose `into` gives the card
/// effect; a rule's resolved objects ([`logic::PutObjects`]) become a [`logic::Put`],
/// whose `into` gives the rule's [`logic::Outcome`].
pub trait PutArg {
    /// The builder `put` returns for this kind of argument.
    type Builder;

    /// The builder holding this argument.
    fn into_put(self) -> Self::Builder;
}

use crate::events;
use crate::logic;
use crate::terms;
const fn put_effect(object: logic::PutObject) -> logic::PutEffect {
    logic::PutEffect {
        object,
        from: None,
        tapped: false,
        enters_face: None,
        attacking: None,
        library_position: None,
    }
}

#[rustfmt::skip]
impl logic::PutArg for logic::PutObject {
    type Builder = logic::PutEffect;

    fn into_put(self) -> Self::Builder {
        put_effect(self)
    }
}

#[rustfmt::skip]
impl logic::PutArg for logic::Target {
    type Builder = logic::PutEffect;

    fn into_put(self) -> Self::Builder {
        put_effect(self.into())
    }
}

#[rustfmt::skip]
impl logic::PutArg for terms::ArgRef {
    type Builder = logic::PutEffect;

    fn into_put(self) -> Self::Builder {
        put_effect(self.into())
    }
}

#[rustfmt::skip]
impl logic::PutArg for terms::Selection {
    type Builder = logic::PutEffect;

    fn into_put(self) -> Self::Builder {
        put_effect(self.into())
    }
}

#[rustfmt::skip]
impl logic::PutArg for terms::This {
    type Builder = logic::PutEffect;

    fn into_put(self) -> Self::Builder {
        put_effect(self.into())
    }
}

#[rustfmt::skip]
impl logic::PutArg for logic::Created {
    type Builder = logic::PutEffect;

    fn into_put(self) -> Self::Builder {
        put_effect(self.into())
    }
}

#[rustfmt::skip]
impl logic::PutArg for logic::Found {
    type Builder = logic::PutEffect;

    fn into_put(self) -> Self::Builder {
        put_effect(self.into())
    }
}

#[rustfmt::skip]
impl logic::PutArg for events::MoveToZoneRoles {
    type Builder = logic::PutEffect;

    fn into_put(self) -> Self::Builder {
        put_effect(self.into())
    }
}

// no test_usage necessary
