use crate::views;

pub fn spread_for(fan_index: usize, hovered_slot: Option<usize>) -> f32 {
    hovered_slot.map_or(0.0, |hovered| {
        let magnitude = match fan_index.abs_diff(hovered) {
            1 => views::HAND_FAN_NEAR_SPREAD,
            2 => views::HAND_FAN_FAR_SPREAD,
            _ => 0.0,
        };
        if fan_index < hovered {
            -magnitude
        } else {
            magnitude
        }
    })
}

#[cfg(test)]
mod tests {
    use crate::views;

    use super::spread_for;

    #[test]
    fn test_usage() {
        assert_eq!(spread_for(2, None), 0.0);
        assert_eq!(spread_for(2, Some(3)), -views::HAND_FAN_NEAR_SPREAD);
        assert_eq!(spread_for(4, Some(3)), views::HAND_FAN_NEAR_SPREAD);
        assert_eq!(spread_for(5, Some(3)), views::HAND_FAN_FAR_SPREAD);
        assert_eq!(spread_for(9, Some(3)), 0.0);
    }
}
