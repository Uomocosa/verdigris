use crate::terms;

pub fn stamp_instance(modification: &mut terms::Modification, id: terms::KeywordId, instance: u32) {
    match modification {
        terms::Modification::CastingCost(cost) => match &mut **cost {
            terms::CastingCost::Alternative(alternative) => {
                if alternative.id == terms::KeywordId("") {
                    alternative.id = id;
                }
                alternative.instance = instance;
            }
            terms::CastingCost::Additional(additional) => {
                if additional.id == terms::KeywordId("") {
                    additional.id = id;
                }
                additional.instance = instance;
            }
        },
        terms::Modification::Triggered(ability) => ability.stamp_paid_instance(id, instance),
        terms::Modification::Activated(ability) => ability.stamp_paid_instance(id, instance),
        terms::Modification::Continuous(continuous) => continuous.stamp_paid_instance(id, instance),
        terms::Modification::AnyTime(any_time) => {
            any_time.stamp_paid_instance(id, instance);
        }
        terms::Modification::StateBased(state_based) => {
            state_based.stamp_paid_instance(id, instance);
        }
        terms::Modification::Spell(effect) | terms::Modification::SpellBefore(effect) => {
            effect.stamp_paid_instance(id, instance);
        }
        terms::Modification::Rule(change) => {
            if let terms::Change::Restrict { restriction, .. } = &mut change.change
                && restriction.id.card.is_empty()
            {
                restriction.id.card = *id;
            }
            change.stamp_paid_instance(id, instance);
        }
        terms::Modification::Characteristic(terms::Layered::GainAbilities(abilities)) => {
            for ability in abilities {
                ability.stamp_paid_instance(id, instance);
            }
        }
        terms::Modification::TextChange(change) => change.stamp_paid_instance(id, instance),
        terms::Modification::ModeCount(_) | terms::Modification::Characteristic(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::THIS;
    use crate::card_text::any_zone_other_than;
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::stamp_instance;

    #[test]
    fn test_usage() {
        let id = terms::KeywordId("702.157a/squad");
        let mut modification = terms::Modification::from(terms::ActivatedAbility::Mana {
            cost: logic::Cost::default().into(),
            produces: logic::ManaType::Colorless,
            zone: terms::ZoneName::Battlefield,
            timing: terms::Timing::Instant,
        });
        stamp_instance(&mut modification, id, 1);
        let mut cost_modification = terms::Modification::CastingCost(Box::new(
            terms::CastingCost::Additional(Box::new(terms::AdditionalCost::optional(id, cost![2]))),
        ));
        stamp_instance(&mut cost_modification, id, 1);
        let kicker_id = terms::KeywordId("702.33a/kicker");
        let mut multikicker_cost =
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Additional(Box::new(
                terms::AdditionalCost::optional(kicker_id, cost![2]),
            ))));
        stamp_instance(&mut multikicker_cost, id, 1);
        assert_eq!(
            multikicker_cost,
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Additional(Box::new(
                terms::AdditionalCost {
                    instance: 1,
                    ..terms::AdditionalCost::optional(kicker_id, cost![2])
                },
            ))))
        );
        assert_eq!(
            cost_modification,
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Additional(Box::new(
                terms::AdditionalCost {
                    instance: 1,
                    ..terms::AdditionalCost::optional(id, cost![2])
                },
            ))))
        );
        let mut restriction: terms::Modification =
            THIS.cant_be_cast_from(&any_zone_other_than(GRAVEYARD));
        stamp_instance(&mut restriction, id, 0);
        let terms::Modification::Rule(change) = &restriction else {
            panic!("a cast restriction is a rule change");
        };
        let terms::Change::Restrict { restriction, .. } = &change.change else {
            panic!("a cast restriction restricts the cast");
        };
        assert_eq!(
            restriction.id.card, "702.157a/squad",
            "an unstamped cast restriction takes the keyword's id"
        );
    }
}
