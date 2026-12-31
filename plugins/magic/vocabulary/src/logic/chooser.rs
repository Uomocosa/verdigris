use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// Who a rule asks to choose cards.
///
/// The controller of each group, or one named player for every group. In the
/// first case which player that is rides on the groups themselves: each
/// group's first card names its controller, so one word serves every player
/// at once (704.5j). A named player is the chooser whatever the groups hold:
/// the milling player choosing among all the permanents is asked, not the
/// controller of the first one. No choice id rides here: a question belongs
/// to the rule that asks it, and the engine stamps that rule's id when it
/// fills the game the rule runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chooser {
    Controller,
    Player(terms::PlayerId),
}

#[atomic_delegates]
impl Chooser {
    /// Ask for `count` cards chosen from `groups`: `CONTROLLER.choose(1, &copies)`.
    #[must_use]
    pub fn choose(self, count: u32, groups: &logic::Groups) -> logic::Question {}
}
