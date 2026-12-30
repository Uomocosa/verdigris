use crate::ENTER;
use crate::events;
use crate::logic;
use crate::terms;

/// The controller of a permanent: by default, the player under whose control it entered the
/// battlefield.
///
/// 110.2. A permanent’s owner is the same as the owner of the card that represents it (unless it’s
/// a token; see rule 111.2). A permanent’s controller is, by default, the player under whose
/// control it entered the battlefield. Every permanent has a controller.
///
/// 613.1b Layer 2: Control-changing effects are applied.
///
/// # See also
///
/// 702.30a Echo is a triggered ability. “Echo [cost]” means “At the beginning of your upkeep, if
/// this permanent came under your control since the beginning of your last upkeep, sacrifice it
/// unless you pay [cost].”
///
/// 603.10d Abilities that trigger when a player loses control of an object or when a player’s
/// opponent gains control of an object from that player look back in time.
///
/// # Notes
///
/// `|` of two definitions erases their role sets, so a trigger on this definition takes `|_|`.
pub const COME_UNDER_CONTROL: logic::Definition = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("110.2/come-under-control");

fn default() -> logic::Definition {
    ENTER
        | logic::Definition::<logic::NoRoles>::event_by::<events::GainControl>(
            events::GainControl::OBJECT,
        )
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic::event::Event;
    use crate::terms;

    use super::COME_UNDER_CONTROL;

    #[test]
    fn test_usage() {
        assert_eq!(
            COME_UNDER_CONTROL.events(),
            [
                (
                    events::MoveToZone::ID,
                    terms::ArgRef::NewObjectIn {
                        object: events::MoveToZone::OBJECT,
                        zone: events::MoveToZone::TO,
                    },
                ),
                (
                    events::GainControl::ID,
                    terms::ArgRef::Arg(events::GainControl::OBJECT),
                ),
            ]
        );
    }
}
