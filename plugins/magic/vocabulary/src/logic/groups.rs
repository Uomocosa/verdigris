use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::logic;
use crate::terms;

/// Cards grouped as a rule grouped them, for example the copies the legend rule asks
/// about one group at a time (704.5j).
#[derive(Debug, Clone, PartialEq, Default, Deref)]
pub struct Groups {
    pub groups: Vec<Vec<terms::Card>>,
}

#[atomic_delegates]
impl Groups {
    /// Every card in the groups except `kept`, in group order (704.5j: the rest are put
    /// into their owners' graveyards).
    #[must_use]
    pub fn except(self, kept: &[terms::Card]) -> logic::All {}
}
