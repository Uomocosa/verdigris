use crate::terms;

#[rustfmt::skip]
pub fn fill_cast_zone(kind: &mut terms::EffectKind, zone: terms::ZoneName) {
    match kind {
        terms::EffectKind::CastForAlternativeCost(cost) => {
            if cost.id == terms::KeywordId("") { cost.from = Some(zone); }
            if let Some(otherwise) = &mut cost.otherwise { otherwise.fill_cast_zone(zone); }
        }
        terms::EffectKind::MayOrElse { then, otherwise } => { then.fill_cast_zone(zone); otherwise.fill_cast_zone(zone); }
        terms::EffectKind::Conditional { then, otherwise, .. } => { then.fill_cast_zone(zone); otherwise.fill_cast_zone(zone); }
        terms::EffectKind::Each(_, effect) => effect.fill_cast_zone(zone),
        terms::EffectKind::ForEachPlayers { effect, .. }
        | terms::EffectKind::ForEachObjects { effect, .. } => effect.fill_cast_zone(zone),
        terms::EffectKind::CreateDelayedTrigger(ability) => ability.effect.fill_cast_zone(zone),
        terms::EffectKind::ExileFromTop { then: Some(then), .. }
        | terms::EffectKind::RevealTop { then: Some(then), .. }
        | terms::EffectKind::LookAtTop { then: Some(then), .. }
        | terms::EffectKind::Search { then: Some(then), .. } => then.fill_cast_zone(zone),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::terms;

    use super::fill_cast_zone;

    #[test]
    fn test_usage() {
        let mut unnamed = terms::EffectKind::CastForAlternativeCost(Box::new(
            terms::ActionCost::mana_only(terms::KeywordId(""), cost![R], terms::ZoneName::Hand),
        ));
        fill_cast_zone(&mut unnamed, terms::ZoneName::Exile);
        assert_eq!(
            unnamed,
            terms::EffectKind::CastForAlternativeCost(Box::new(terms::ActionCost::mana_only(
                terms::KeywordId(""),
                cost![R],
                terms::ZoneName::Exile,
            )))
        );
        let mut named =
            terms::EffectKind::CastForAlternativeCost(Box::new(terms::ActionCost::mana_only(
                terms::KeywordId("702.35a/madness"),
                cost![R],
                terms::ZoneName::Hand,
            )));
        fill_cast_zone(&mut named, terms::ZoneName::Exile);
        assert_eq!(
            named,
            terms::EffectKind::CastForAlternativeCost(Box::new(terms::ActionCost::mana_only(
                terms::KeywordId("702.35a/madness"),
                cost![R],
                terms::ZoneName::Hand,
            )))
        );
    }
}
