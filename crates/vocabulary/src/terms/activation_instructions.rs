use crate::logic;
use crate::terms;

/// The activation instructions printed after an activated ability's effect (CR 602.1b).
///
/// 602.1b Some text after the colon of an activated ability states instructions that must be
/// followed while activating that ability. Such text may state which players can activate that
/// ability, may restrict when a player can activate the ability, or may define some aspect of the
/// activation cost. This text is not part of the ability’s effect. It functions at all times. If an
/// activated ability has any activation instructions, they appear last, after the ability’s effect.
///
/// # Notes
///
/// Only `only_if` and `limit` are modelled today; the other kinds of instruction in 602.1b need a
/// card that prints them.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize)]
pub struct ActivationInstructions {
    pub only_if: Option<logic::Condition>,
    pub limit: terms::ActivationLimit,
}
