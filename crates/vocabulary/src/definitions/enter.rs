use crate::prelude::*;

/// 603.6a
///
/// Enters-the-battlefield abilities trigger when a permanent enters the battlefield. These
/// are written, “When [this object] enters, . . . ” or “Whenever a [type] enters, . . .” Each time
/// an event puts one or more permanents onto the battlefield, all permanents on the battlefield
/// (including the newcomers) are checked for any enters-the-battlefield triggers that match the
/// event.
///
/// # See also
///
/// Then the event moves the object. Entering is this same move event, with the new object found in
/// the destination zone by 400.7e. (CR 400.6)
///
/// # Notes
///
/// 110.2a/616.1b: which player an object enters under is not modelled by this definition yet;
/// `enters_under` is deferred. Card text naming a player is applied by the rule that announces
/// the move.
///
/// 614.12. Some replacement effects modify how a permanent enters the battlefield. (See rules
/// 614.1c–d.) Such effects may come from the permanent itself if they affect only that permanent
/// (as opposed to a general subset of permanents that includes it). They may also come from other
/// sources. To determine which replacement effects apply and how they apply, check the
/// characteristics of the permanent as it would exist on the battlefield, taking into account
/// replacement effects that have already modified how it enters the battlefield (see rule 616.1),
/// continuous effects from the permanent’s own static abilities that would apply to it once it’s on
/// the battlefield, and continuous effects that already exist and would apply to the permanent.
/// `enter_the_battlefield()` filters the object as it is now, not as it would exist on the
/// battlefield; an effect that applies to a spell or a just-created token only once it is on the
/// battlefield is not seen. Named stopgap.
pub const ENTER: logic::Definition<events::MoveToZone> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("603.6a/enter");

fn default() -> logic::Definition {
    (logic::Condition::EventIs(
        events::MoveToZone::ID,
        terms::ArgRef::NewObjectIn {
            object: events::MoveToZone::OBJECT,
            zone: events::MoveToZone::TO,
        },
    ) & zone_is(BATTLEFIELD).of(events::MoveToZone::TO))
    .into()
}
