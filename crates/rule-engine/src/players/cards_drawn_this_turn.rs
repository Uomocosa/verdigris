use bevy::prelude::Component;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardsDrawnThisTurn {
    pub count: u32,
    pub turn_number: u32,
}

impl CardsDrawnThisTurn {
    pub const NONE: Self = Self {
        count: 0,
        turn_number: 0,
    };
}

impl CardsDrawnThisTurn {
    #[must_use]
    pub const fn count_for(&self, turn_number: u32) -> u32 {
        if self.turn_number == turn_number {
            self.count
        } else {
            0
        }
    }
}

impl CardsDrawnThisTurn {
    pub const fn record_draw(&mut self, turn_number: u32, count: u32) {
        self.count = if self.turn_number == turn_number {
            self.count.saturating_add(count)
        } else {
            count
        };
        self.turn_number = turn_number;
    }
}

#[cfg(test)]
mod tests {
    use super::CardsDrawnThisTurn;

    #[test]
    fn test_usage() {
        let mut drawn = CardsDrawnThisTurn::NONE;
        assert_eq!(drawn.count_for(1), 0);
        drawn.record_draw(1, 1);
        assert_eq!(drawn.count_for(1), 1);
        assert_eq!(drawn.count_for(2), 0);
        drawn.record_draw(2, 2);
        assert_eq!(drawn.count_for(2), 2);
    }
}
