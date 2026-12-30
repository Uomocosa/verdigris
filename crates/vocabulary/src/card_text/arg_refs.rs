use crate::logic;
use crate::terms;

#[must_use]
pub fn linked_objects(designation: terms::Designation) -> terms::ArgRef {
    terms::ArgRef::TriggerArg(terms::ArgId(*designation))
}

#[must_use]
pub fn owner_of_linked(designation: terms::Designation) -> terms::ArgRef {
    terms::ArgRef::OwnerOf(terms::ArgId(*designation))
}

#[must_use]
pub const fn cards_exiled_with(this: terms::This) -> terms::ArgRef {
    let _ = this;
    terms::ArgRef::ExiledByPair
}

#[must_use]
pub const fn this_way() -> logic::Condition {
    logic::Condition::ThisWay
}

#[must_use]
pub const fn top_card_of(library: terms::Library) -> terms::ArgRef {
    let terms::Subject::One(reference) = library.of else {
        return terms::ArgRef::Created;
    };
    let player = match reference {
        terms::ArgRef::Arg(id)
        | terms::ArgRef::ControllerOf(id)
        | terms::ArgRef::OwnerOf(id)
        | terms::ArgRef::SourceOf(id)
        | terms::ArgRef::DefendingPlayerOf(id)
        | terms::ArgRef::TriggerArg(id)
        | terms::ArgRef::ControllerOfTriggerArg(id) => id,
        terms::ArgRef::NewObjectIn { .. }
        | terms::ArgRef::TopCardOfLibrary { .. }
        | terms::ArgRef::Entity(_)
        | terms::ArgRef::Created
        | terms::ArgRef::Chosen
        | terms::ArgRef::LookedOne
        | terms::ArgRef::LookedRest
        | terms::ArgRef::ExiledLast
        | terms::ArgRef::GiftRecipient
        | terms::ArgRef::ExiledByPair
        | terms::ArgRef::ChosenTargetPlayer(_)
        | terms::ArgRef::EachPlayer
        | terms::ArgRef::EachObject => return terms::ArgRef::Created,
    };
    terms::ArgRef::TopCardOfLibrary { player }
}
