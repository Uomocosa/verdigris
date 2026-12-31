use crate::logic;
use crate::terms;

/// A choice one player makes among players (507.1: the attacking player chooses one
/// of their opponents to become the defending player).
///
/// `id` is the choice's own id when the question's word knows it; `None` means the
/// calling rule's id, which the filled game carries and `Game::ask` stamps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerQuestion {
    pub id: Option<terms::ChoiceId>,
    pub chooser: Option<terms::PlayerId>,
    pub count: u32,
    pub pool: logic::Players,
}
