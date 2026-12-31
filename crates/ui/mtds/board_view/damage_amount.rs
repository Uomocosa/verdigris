use crate::BoardView;

pub fn damage_amount(view: &BoardView, number: u32) -> u32 {
    view.damage_amounts
        .iter()
        .find(|(candidate, _)| *candidate == number)
        .map_or(0, |(_, amount)| *amount)
}

// no test_usage necessary
