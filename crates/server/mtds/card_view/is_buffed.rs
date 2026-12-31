use crate::CardView;

pub fn is_buffed(card: &CardView) -> bool {
    card.power_toughness.is_some_and(|current| {
        card.printed_power_toughness.is_some_and(|printed| {
            current.power > printed.power || current.toughness > printed.toughness
        })
    })
}

// no test_usage necessary
