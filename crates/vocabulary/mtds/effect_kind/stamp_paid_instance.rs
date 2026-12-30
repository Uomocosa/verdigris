use crate::terms;

#[rustfmt::skip]
pub fn stamp_paid_instance(kind: &mut terms::EffectKind, id: terms::KeywordId, instance: u32) {
    match kind {
        terms::EffectKind::Damage(amount) | terms::EffectKind::Draw(amount)
        | terms::EffectKind::Mill(amount) | terms::EffectKind::LoseLife(amount)
        | terms::EffectKind::GainLife(amount) | terms::EffectKind::IncreaseSpeed(amount)
        | terms::EffectKind::Discard(amount)
        | terms::EffectKind::PutCounters { amount, .. } | terms::EffectKind::RemoveCounters { amount, .. }
        | terms::EffectKind::MoveCounters { amount, .. } => amount.stamp_paid_instance(id, instance),
        terms::EffectKind::PutIntoZone { counters, .. } => {
            for counter in counters { counter.count.stamp_paid_instance(id, instance); }
        }
        terms::EffectKind::Exchange(filter) => filter.stamp_paid_instance(id, instance),
        terms::EffectKind::CreateTokens { count, .. } | terms::EffectKind::CreateCopyTokens { count, .. }
        | terms::EffectKind::CopySpell { count, .. } => count.stamp_paid_instance(id, instance),
        terms::EffectKind::ExileFromTop { until, then: Some(then), .. } => {
            until.stamp_paid_instance(id, instance);
            then.stamp_paid_instance(id, instance);
        }
        terms::EffectKind::ExileFromTop { until, .. } => until.stamp_paid_instance(id, instance),
        terms::EffectKind::RevealTop { filter, then, .. } => {
            if let Some(filter) = filter { filter.stamp_paid_instance(id, instance); }
            if let Some(then) = then { then.stamp_paid_instance(id, instance); }
        }
        terms::EffectKind::LookAtTop { then: Some(then), .. } => then.stamp_paid_instance(id, instance),
        terms::EffectKind::Search { count, filter, then, .. } => {
            count.stamp_paid_instance(id, instance);
            filter.stamp_paid_instance(id, instance);
            if let Some(then) = then { then.stamp_paid_instance(id, instance); }
        }
        terms::EffectKind::Sacrifice { count, filter } | terms::EffectKind::Choose { count, filter, .. } => {
            count.stamp_paid_instance(id, instance);
            filter.stamp_paid_instance(id, instance);
        }
        terms::EffectKind::CreateDelayedTrigger(ability) => ability.stamp_paid_instance(id, instance),
        terms::EffectKind::ModifyPowerToughness { power, toughness } => {
            power.stamp_paid_instance(id, instance);
            toughness.stamp_paid_instance(id, instance);
        }
        terms::EffectKind::Each(filter, effect) => {
            filter.stamp_paid_instance(id, instance);
            effect.stamp_paid_instance(id, instance);
        }
        terms::EffectKind::ForEachPlayers { effect, .. } => {
            effect.stamp_paid_instance(id, instance);
        }
        terms::EffectKind::ForEachObjects { filter, effect } => {
            filter.stamp_paid_instance(id, instance);
            effect.stamp_paid_instance(id, instance);
        }
        terms::EffectKind::Conditional { when, then, otherwise } => {
            when.stamp_paid_instance(id, instance);
            then.stamp_paid_instance(id, instance);
            otherwise.stamp_paid_instance(id, instance);
        }
        terms::EffectKind::MayOrElse { then, otherwise } => {
            then.stamp_paid_instance(id, instance);
            otherwise.stamp_paid_instance(id, instance);
        }
        terms::EffectKind::Pay(scaled) => scaled.times.stamp_paid_instance(id, instance),
        terms::EffectKind::Modes(modes) => {
            for mode in &mut modes.modes { mode.stamp_paid_instance(id, instance); }
            for cost in &mut modes.mode_costs {
                if cost.id == id { cost.instance = instance; }
            }
        }
        terms::EffectKind::CastForAlternativeCost(cost) => {
            if cost.id == terms::KeywordId("") { cost.id = id; }
            if cost.id == id { cost.instance = instance; }
            if let Some(otherwise) = &mut cost.otherwise { otherwise.stamp_paid_instance(id, instance); }
        }
        terms::EffectKind::ApplyModification(modification) => modification.stamp_instance(id, instance),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::terms;

    use super::stamp_paid_instance;

    #[test]
    fn test_usage() {
        let id = terms::KeywordId("702.157a/squad");
        let mut kind = terms::EffectKind::Draw(terms::Amount::PaidAdditionalCost {
            id,
            instance: 0,
            of: THIS.into(),
        });
        stamp_paid_instance(&mut kind, id, 1);
        assert_eq!(
            kind,
            terms::EffectKind::Draw(terms::Amount::PaidAdditionalCost {
                id,
                instance: 1,
                of: THIS.into(),
            })
        );
        stamp_paid_instance(&mut kind, terms::KeywordId("702.33a/kicker"), 2);
        assert_eq!(
            kind,
            terms::EffectKind::Draw(terms::Amount::PaidAdditionalCost {
                id,
                instance: 1,
                of: THIS.into(),
            })
        );
    }
}
