use crate::logic;
use crate::terms;

/// 602.1.
///
/// Activated abilities have a cost and an effect. They are written as “[Cost]: [Effect.]
/// [Activation instructions (if any).]”
///
/// # See also
///
/// 113.3b Activated abilities have a cost and an effect. They are written as “[Cost]: [Effect.]
/// [Activation instructions (if any).]” A player may activate such an ability whenever they have
/// priority. Doing so puts it on the stack, where it remains until it’s countered, it resolves, or
/// it otherwise leaves the stack. See rule 602, “Activating Activated Abilities.”
///
/// 605.1a An activated ability is a mana ability if it meets all of the following criteria: it
/// doesn’t require a target (see rule 115.6), it could add mana to a player’s mana pool when it
/// resolves, and it’s not a loyalty ability. (See rule 606, “Loyalty Abilities.”)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivatedAbility {
    /// A mana-producing ability: no target, no stack.
    Mana {
        cost: terms::ActivationCost,
        produces: logic::ManaType,
    },
    /// An ability with an effect that uses the stack.
    Effect {
        cost: terms::ActivationCost,
        effect: Box<logic::Effect>,
    },
}
