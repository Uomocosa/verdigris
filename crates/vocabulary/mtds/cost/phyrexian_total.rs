use crate::logic;

pub fn phyrexian_total(cost: &logic::Cost) -> u32 {
    let mut total = 0u32;
    for symbol in cost.phyrexian {
        total = total.saturating_add(u32::from(symbol));
    }
    for symbol in cost.phyrexian_hybrid {
        total = total.saturating_add(u32::from(symbol));
    }
    total
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::phyrexian_total;

    #[test]
    fn test_usage() {
        assert_eq!(phyrexian_total(&cost![1, G]), 0);
        assert_eq!(
            phyrexian_total(&logic::Cost::default().with_phyrexian(terms::Color::Red)),
            1
        );
        assert_eq!(
            phyrexian_total(
                &logic::Cost::default()
                    .with_phyrexian(terms::Color::Red)
                    .with_phyrexian_hybrid(terms::Color::Green, terms::Color::Blue)
            ),
            2
        );
    }
}
