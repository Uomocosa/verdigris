/// The tap or untap symbol in an activation cost.
///
/// # See also
///
/// 107.6. The untap symbol is {Q}. The untap symbol in an activation cost means “Untap this
/// permanent.” A permanent that’s already untapped can’t be untapped again to pay the cost. A
/// creature’s activated ability with the untap symbol in its activation cost can’t be activated
/// unless the creature has been under its controller’s control continuously since their most
/// recent turn began. See rule 302.6.
///
/// 701.26a To tap a permanent, turn it sideways from an upright position. Only untapped permanents
/// can be tapped.
///
/// 701.26b To untap a permanent, rotate it back to the upright position from a sideways position.
/// Only tapped permanents can be untapped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PermanentActivation {
    Tap,
    Untap,
}
