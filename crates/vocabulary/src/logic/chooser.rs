use atomic_delegate_macros::atomic_delegates;

use crate::logic;

/// The player whose choice a rule is asking for (the `CONTROLLER` of the groups).
///
/// Which player that is rides on the groups themselves: each group's first card names
/// its controller, so one word serves every player at once (704.5j).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Chooser;

#[atomic_delegates]
impl Chooser {
    /// Ask for `count` cards chosen from `groups`: `CONTROLLER.choose(1, &copies)`.
    #[must_use]
    pub fn choose(self, count: u32, groups: &logic::Groups) -> logic::Question {}
}
