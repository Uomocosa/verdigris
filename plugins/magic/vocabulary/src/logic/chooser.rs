use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// The player whose choice a rule is asking for (the `CONTROLLER` of the groups),
/// together with the id of the choice being asked.
///
/// Which player that is rides on the groups themselves: each group's first card names
/// its controller, so one word serves every player at once (704.5j). The id rides on
/// the chooser word, so the question it builds carries its own choice id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chooser {
    pub id: terms::ChoiceId,
}

#[atomic_delegates]
impl Chooser {
    /// Ask for `count` cards chosen from `groups`: `CONTROLLER.choose(1, &copies)`.
    #[must_use]
    pub fn choose(self, count: u32, groups: &logic::Groups) -> logic::Question {}
}
