use crate::logic;
use crate::terms;

pub fn fill_cast_zone(effect: &mut logic::Effect, zone: terms::ZoneName) {
    effect.kind.fill_cast_zone(zone);
    for kind in effect.follow_ups.iter_mut().flatten() {
        kind.fill_cast_zone(zone);
    }
    if let Some(then) = &mut effect.then {
        then.fill_cast_zone(zone);
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::cost;
    use crate::terms;

    use super::fill_cast_zone;

    #[test]
    fn test_usage() {
        let mut effect = THIS.cast_for(cost![R]);
        fill_cast_zone(&mut effect, terms::ZoneName::Exile);
        assert_eq!(
            effect.kind,
            terms::EffectKind::CastForAlternativeCost(Box::new(terms::AlternativeCost::mana_only(
                terms::KeywordId(""),
                cost![R],
                terms::ZoneName::Exile,
            ),))
        );
    }
}
