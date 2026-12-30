use atomic_delegate_macros::atomic_delegates;
use magic_vocabulary::terms;

use crate::abilities;

#[derive(Debug, Default)]
pub struct PairNumbering {
    pub opened: u32,
    pub open: Option<terms::LinkPair>,
}

impl PairNumbering {
    pub const fn open_pair(&mut self) -> terms::LinkPair {
        let pair = terms::LinkPair(self.opened);
        *self = Self {
            opened: self.opened.saturating_add(1),
            open: Some(pair),
        };
        pair
    }
}

#[atomic_delegates]
impl PairNumbering {
    pub fn number_replacement_pairs(&mut self, abilities: &mut [abilities::Continuous]) {}

    pub fn number_trigger_pairs(&mut self, abilities: &mut [abilities::TriggeredAbility]) {}
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::terms;

    use super::PairNumbering;

    #[test]
    fn test_usage() {
        let mut pairs = PairNumbering::default();
        assert_eq!(pairs.open_pair(), terms::LinkPair(0));
        assert_eq!(pairs.open_pair(), terms::LinkPair(1));
        assert_eq!(pairs.open, Some(terms::LinkPair(1)));
    }
}
