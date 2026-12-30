use crate::MINUS_ONE_MINUS_ONE;
use crate::PLUS_ONE_PLUS_ONE;
use crate::cards;
use crate::counters;

pub fn with_counters(
    mut characteristics: cards::Characteristics,
    held: Option<&counters::Counters>,
) -> cards::Characteristics {
    if characteristics.on_battlefield && characteristics.loyalty.is_some() {
        characteristics.loyalty = Some(held.map_or(0, |held| held.get(magic_vocabulary::LOYALTY)));
    }
    let Some(held) = held else {
        return characteristics;
    };
    let Some(base) = characteristics.power_toughness else {
        return characteristics;
    };
    let plus = i32::try_from(held.get(PLUS_ONE_PLUS_ONE)).unwrap_or(i32::MAX);
    let minus = i32::try_from(held.get(MINUS_ONE_MINUS_ONE)).unwrap_or(i32::MAX);
    let delta = plus.saturating_sub(minus);
    characteristics.power_toughness = Some(cards::PowerToughness {
        power: base.power.saturating_add(delta),
        toughness: base.toughness.saturating_add(delta),
    });
    characteristics
}

#[cfg(test)]
mod tests {
    use crate::MINUS_ONE_MINUS_ONE;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::cards;
    use crate::counters;
    use crate::pt;
    use crate::testing;

    use super::with_counters;

    #[test]
    fn test_usage() {
        let bears = (testing::GRIZZLY_BEARS.definition)();
        let from_printed = cards::Characteristics::from_printed(&bears, true);
        let mut held = counters::Counters::default();
        held.add(PLUS_ONE_PLUS_ONE, 3);
        held.add(MINUS_ONE_MINUS_ONE, 1);
        assert_eq!(
            with_counters(from_printed.clone(), Some(&held)).power_toughness,
            Some(pt!(4, 4))
        );
        assert_eq!(
            with_counters(from_printed, None).power_toughness,
            Some(pt!(2, 2))
        );
        let spell = cards::instant("Murder", cards::Mana::default());
        let spell_from_printed = cards::Characteristics::from_printed(&spell, true);
        assert_eq!(
            with_counters(spell_from_printed, Some(&held)).power_toughness,
            None
        );
    }
}
