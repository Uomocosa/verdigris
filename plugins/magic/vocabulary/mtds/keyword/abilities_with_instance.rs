use crate::keywords;
use crate::logic;
use crate::terms;

pub fn abilities_with_instance(
    keyword: &logic::Keyword,
    instance: u32,
) -> Vec<terms::Modification> {
    fn fill_kind(kind: &mut terms::EffectKind, below: &[logic::Ability]) {
        match kind {
            terms::EffectKind::ApplyModification(terms::Modification::Characteristic(
                terms::Layered::GainAbilitiesPrintedBelow,
            )) => {
                *kind = terms::EffectKind::ApplyModification(terms::Modification::Characteristic(
                    terms::Layered::GainAbilities(below.to_vec()),
                ));
            }
            terms::EffectKind::Conditional {
                then, otherwise, ..
            } => {
                fill_kind(then, below);
                fill_kind(otherwise, below);
            }
            terms::EffectKind::Each(_, nested) => fill_kind(nested, below),
            terms::EffectKind::ForEachPlayers { effect, .. }
            | terms::EffectKind::ForEachObjects { effect, .. } => fill_effect(effect, below),
            terms::EffectKind::MayOrElse { then, otherwise } => {
                fill_effect(then, below);
                fill_effect(otherwise, below);
            }
            terms::EffectKind::Modes(modes) => {
                for mode in &mut modes.modes {
                    fill_effect(mode, below);
                }
            }
            terms::EffectKind::ExileFromTop { then, .. }
            | terms::EffectKind::RevealTop { then, .. }
            | terms::EffectKind::LookAtTop { then, .. }
            | terms::EffectKind::Search { then, .. } => {
                if let Some(then) = then {
                    fill_effect(then, below);
                }
            }
            _ => {}
        }
    }
    fn fill_effect(effect: &mut logic::Effect, below: &[logic::Ability]) {
        fill_kind(&mut effect.kind, below);
        for kind in effect.follow_ups.iter_mut().flatten() {
            fill_kind(kind, below);
        }
        if let Some(then) = &mut effect.then {
            fill_effect(then, below);
        }
    }
    fn fill_printed_below(modification: &mut terms::Modification, below: &[logic::Ability]) {
        match modification {
            terms::Modification::Triggered(triggered) => {
                fill_effect(&mut triggered.effect, below);
            }
            terms::Modification::Spell(effect) => fill_effect(effect, below),
            terms::Modification::Activated(activated) => {
                if let terms::ActivatedAbility::Effect { effect, .. } = &mut **activated {
                    fill_effect(effect, below);
                }
            }
            terms::Modification::Characteristic(terms::Layered::GainAbilitiesPrintedBelow) => {
                *modification = terms::Modification::Characteristic(terms::Layered::GainAbilities(
                    below.to_vec(),
                ));
            }
            _ => {}
        }
    }
    let mut abilities = keyword.abilities.clone();
    if let Some(text) = &keyword.card_text {
        let terms::Abilities(below) = text.below().except(keywords::BACKUP);
        for modification in &mut abilities {
            fill_printed_below(modification, &below);
        }
    }
    abilities
        .into_iter()
        .map(|mut modification| {
            modification.stamp_instance(keyword.id, instance);
            modification
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::abilities_with_instance;

    #[test]
    fn test_usage() {
        let plain = logic::Keyword::from_plain(terms::KeywordId("test/plain"), vec![]);
        assert_eq!(abilities_with_instance(&plain, 2), Vec::new());
        let squad = keywords::squad(cost![2]);
        let stamped = abilities_with_instance(&squad, 1);
        assert_eq!(stamped.len(), 2);
        assert_eq!(
            stamped[0],
            terms::Modification::Cost(Box::new(terms::ActionCost {
                instance: 1,
                ..terms::ActionCost::optional(terms::KeywordId("702.157a/squad"), cost![2],)
                    .any_number_of_times()
            }))
        );
        let text = std::sync::Arc::new(vec![
            logic::Ability::from(keywords::backup(1)),
            logic::Ability::from(keywords::vigilance()),
        ]);
        let backup = keywords::backup(1).with_card_text(terms::CardText::at(text, 0));
        let expanded = abilities_with_instance(&backup, 0);
        let terms::Modification::Triggered(trigger) = &expanded[0] else {
            panic!("backup's only modification is its triggered ability");
        };
        let Some(terms::EffectKind::Conditional { then, .. }) = &trigger.effect.follow_ups[0]
        else {
            panic!(
                "702.165a: the gain is conditional on the chosen creature being another creature"
            );
        };
        assert_eq!(
            **then,
            terms::EffectKind::ApplyModification(terms::Modification::Characteristic(
                terms::Layered::GainAbilities(vec![logic::Ability::from(keywords::vigilance())]),
            )),
            "702.165a: the printed-below word is filled inside its conditional"
        );
        let terms::Modification::Triggered(ability) = &stamped[1] else {
            panic!("squad's second ability is its enters triggered ability");
        };
        assert_eq!(
            ability.intervening_if,
            Some(
                crate::logic::Condition::PaidAdditionalCost(terms::KeywordId("702.157a/squad"), 1)
                    .of(crate::THIS)
                    | crate::logic::Condition::PaidAlternativeCost(
                        terms::KeywordId("702.157a/squad"),
                        1
                    )
                    .of(crate::THIS)
            )
        );
    }
}
