use crate::logic;

pub fn mana_value(cost: &logic::Cost) -> u32 {
    let mut value = u32::from(cost.white)
        .saturating_add(u32::from(cost.blue))
        .saturating_add(u32::from(cost.black))
        .saturating_add(u32::from(cost.red))
        .saturating_add(u32::from(cost.green))
        .saturating_add(u32::from(cost.colorless))
        .saturating_add(cost.generic);
    for hybrid in cost.phyrexian_hybrid {
        value = value.saturating_add(u32::from(hybrid));
    }
    for hybrid in cost.hybrid {
        value = value.saturating_add(u32::from(hybrid));
    }
    value
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::mana_value;

    #[test]
    fn test_usage() {
        assert_eq!(mana_value(&cost![3, G, G]), 5);
        assert_eq!(mana_value(&cost![1, W]), 2);
        assert_eq!(mana_value(&cost![2, C]), 3);
        assert_eq!(mana_value(&logic::Cost::default()), 0);
        assert_eq!(
            mana_value(&logic::Cost::default().with_phyrexian(terms::Color::Red)),
            1,
            "202.3g: a Phyrexian symbol contributes 1"
        );
        assert_eq!(
            mana_value(&logic::Cost::default().with_variable()),
            0,
            "202.3e: X counts as 0 off the stack"
        );
        assert_eq!(
            mana_value(
                &logic::Cost {
                    generic: 2,
                    green: 1,
                    blue: 1,
                    ..logic::Cost::default()
                }
                .with_phyrexian_hybrid(terms::Color::Green, terms::Color::Blue)
            ),
            5,
            "202.3f: a hybrid Phyrexian symbol counts once (Tamiyo's mana value is 5)"
        );
        assert_eq!(
            mana_value(
                &logic::Cost {
                    generic: 1,
                    ..logic::Cost::default()
                }
                .with_hybrid(terms::Color::Green, terms::Color::White)
                .with_hybrid(terms::Color::Green, terms::Color::White)
            ),
            3,
            "202.3f: the mana value of a card with mana cost {{1}}{{W/U}}{{W/U}} is 3"
        );
    }
}
