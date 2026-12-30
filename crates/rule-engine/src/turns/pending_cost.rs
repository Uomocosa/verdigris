use crate::players;
use magic_vocabulary::logic::{Effect, Mana};

#[derive(Debug, Clone)]
pub struct PendingCost {
    pub payer: players::PlayerId,
    pub costs: Vec<Effect>,
    pub locked_mana: Option<Mana>,
    pub pending_discards: u32,
}

#[rustfmt::skip]
impl PendingCost {
    #[must_use] pub const fn is_settled(&self) -> bool { self.costs.is_empty() && self.locked_mana.is_none() && self.pending_discards == 0 }
}

#[cfg(test)]
mod tests {
    use crate::testing::*;

    use super::PendingCost;

    #[test]
    fn test_usage() {
        let (_game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let settled = PendingCost {
            payer: player,
            costs: Vec::new(),
            locked_mana: None,
            pending_discards: 0,
        };
        assert!(settled.is_settled(), "no costs left: settled");
        let unsettled = PendingCost {
            pending_discards: 1,
            ..settled
        };
        assert!(!unsettled.is_settled(), "a pending discard: not settled");
    }
}
