use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the attacker is not a creature (CR 508.1a).
pub const NOT_A_CREATURE: logic::RestrictionId =
    logic::RestrictionId::rule("508.1a/not-a-creature");
/// Restriction: the active player does not control the attacker (CR 508.1a).
pub const NOT_CONTROLLED: logic::RestrictionId =
    logic::RestrictionId::rule("508.1a/not-controlled");
/// Restriction: the attacker is tapped (CR 508.1a).
pub const TAPPED: logic::RestrictionId = logic::RestrictionId::rule("508.1a/tapped");
/// Restriction: the attacker has not been controlled since this turn began (CR 508.1a).
pub const SUMMONING_SICK: logic::RestrictionId =
    logic::RestrictionId::rule("508.1a/controlled-since-turn-began");

/// The CR 508.1a attack game action: a creature attacks a player.
///
/// # See also
///
/// 506.2. During the combat phase, the active player is the attacking player; creatures that player
/// controls may attack. During the combat phase of a two-player game, the nonactive player is the
/// defending player; that player, planeswalkers they control, and battles they protect may be
/// attacked.
///
/// 508.1b If the defending player controls any planeswalkers, is the protector of any battles, or
/// the game allows the active player to attack multiple other players, the active player announces
/// which player, planeswalker, or battle each of the chosen creatures is attacking.
///
/// 508.3a An ability that reads “Whenever [a creature] attacks, . . .” triggers if that creature is
/// declared as an attacker. Similarly, “Whenever [a creature] attacks [a player, planeswalker, or
/// battle], . . .” triggers if that creature is declared as an attacker attacking that player or
/// permanent. Such abilities won’t trigger if a creature is put onto the battlefield attacking.
///
/// # Notes
///
/// `player` is the player being attacked at every stage: the 508.1a announcement, the pipeline's
/// `Attempt`/`Resolve`, and the `Did<Attack>` read by triggers (508.1b, 508.3a). The attacking
/// player is the attacker's controller; 506.2 makes that the active player, so the 508.1a control
/// restriction asks about the attacker's controller instead of naming a second player role on the
/// event. Restrictions and replacements that read `attack()`'s `PLAYER` role (`.by(..)` /
/// `.except_by(..)`) therefore read the attacked player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Attack {
    #[arg]
    pub attacker: Entity,
    #[arg]
    pub player: terms::PlayerId,
}

impl Event for Attack {
    const ID: terms::EventId = terms::EventId("508.1a/attack");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::ATTACKER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Attack;

    #[test]
    fn attack_args_are_bound() {
        assert_eq!(Attack::ID, terms::EventId("508.1a/attack"));
        assert_eq!(Attack::HOLDER, terms::ArgRef::Arg(Attack::ATTACKER));
        assert_eq!(Attack::args(), &[Attack::ATTACKER, Attack::PLAYER,]);
        let event = Attack {
            attacker: Entity::PLACEHOLDER,
            player: terms::PlayerId(Entity::PLACEHOLDER),
        };
        assert_eq!(
            event.arg(Attack::ATTACKER),
            Some(logic::ArgValue::Entity(Entity::PLACEHOLDER))
        );
    }
}
