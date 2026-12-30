/// Activation timing of an activated ability.
///
/// 602.5d Activated abilities that read “Activate only as a sorcery” mean the player must follow
/// the timing rules for casting a sorcery spell, though the ability isn’t actually a sorcery. The
/// player doesn’t actually need to have a sorcery card that they could cast.
///
/// # See also
///
/// 307.5. If a spell, ability, or effect states that a player can do something only “any time they
/// could cast a sorcery” or “only as a sorcery,” it means only that the player must have priority,
/// it must be during the main phase of their turn, and the stack must be empty. The player doesn’t
/// need to have a sorcery card they could cast. Effects that would preclude that player from
/// casting a sorcery spell don’t affect the player’s capability to perform that action (unless the
/// action is actually casting a sorcery spell).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Timing {
    Instant,
    Sorcery,
}
