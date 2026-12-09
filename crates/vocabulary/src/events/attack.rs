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
/// `player` is the player being attacked on the `Did<Attack>` event read by triggers (508.1b,
/// 508.3a): the defending player found from the `DefendingPlayer` marker (506.2). The 508.1a
/// legality probe, and the `Attempt`/`Resolve` stages re-checked with its restrictions, instead
/// carry the declaring player in `player`: the Datalog `candidate(E, C, P)` shape binds its
/// second argument to the acting player, and `is_controlled_by(Arg(_))` translates to the
/// viewer-relative `you_control(C)`. The legality rule therefore keeps reading `Attack::PLAYER` as
/// the attacker. The clean alternative is a third argument,
/// `Attack { attacker, player, defender }`, with one meaning per field; it is not done here
/// because it would add a field to ~40 literals in ~20 files.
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
