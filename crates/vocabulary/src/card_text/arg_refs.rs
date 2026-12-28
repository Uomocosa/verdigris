use crate::LIBRARY;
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
pub const fn the_exiled_card() -> terms::ArgRef {
    terms::ArgRef::ExiledByPair
}

#[must_use]
pub const fn this_way() -> logic::Condition {
    logic::Condition::ThisWay
}

#[must_use]
pub fn top_card_of(library: terms::Zone) -> terms::ArgRef {
    let terms::Zone::Owned { name, of } = library else {
        return terms::ArgRef::Created;
    };
    if name != LIBRARY {
        return terms::ArgRef::Created;
    }
    let terms::Subject::One(reference) = of else {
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
        | terms::ArgRef::ExiledNotCast
        | terms::ArgRef::RevealedChosen
        | terms::ArgRef::RevealedNotCast
        | terms::ArgRef::GiftRecipient
        | terms::ArgRef::ExiledByPair
        | terms::ArgRef::ChosenTargetPlayer(_)
        | terms::ArgRef::EachPlayer
        | terms::ArgRef::OtherOpponents => return terms::ArgRef::Created,
    };
    terms::ArgRef::TopCardOfLibrary { player }
}
