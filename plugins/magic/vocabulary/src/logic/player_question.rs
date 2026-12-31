use crate::logic;
use crate::terms;

/// A choice one player makes among players.
///
/// 507.1: the attacking player chooses one of their opponents to become the
/// defending player. No choice id rides here: a question belongs to the rule
/// that asks it, and the engine stamps that rule's id when it fills the game
/// the rule runs on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerQuestion {
    pub chooser: Option<terms::PlayerId>,
    pub count: u32,
    pub pool: logic::Players,
}
