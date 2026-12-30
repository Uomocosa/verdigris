use crate::rules;

pub fn eval_count_condition<E: magic_vocabulary::logic::event::Event>(
    rules: &rules::Rules,
    condition: &rules::Condition,
    event: &E,
    viewpoint: Option<bevy::prelude::Entity>,
    look_back: bool,
) -> bool {
    let arg_value =
        |id: &rules::ArgId| event.arg(*id).or_else(|| rules.resolve_trigger_arg(*id, event));
    let amount = |id: &rules::ArgId| match arg_value(id) {
        Some(rules::ArgValue::Amount(found)) => Some(found),
        Some(rules::ArgValue::Entities(found)) => found.len().try_into().ok(),
        Some(_) | None => None,
    };
    match condition {
        rules::Condition::CountOf(filter, comparison) => {
            rules.eval_count_of(filter, comparison, event)
        }
        rules::Condition::ArgAmount(id, comparison) | rules::Condition::Count(id, comparison) => {
            amount(id).is_some_and(|value| {
                i32::try_from(value).is_ok_and(|narrow| comparison.holds(narrow))
            })
        }
        rules::Condition::ArgCounter(id, kind) => {
            arg_value(id) == Some(rules::ArgValue::Counter(*kind))
        }
        rules::Condition::ArgAtLeastRemainingToughness(id) => viewpoint.is_some_and(|subject| {
            amount(id).is_some_and(|found| found >= rules.remaining_toughness(subject, look_back))
        }),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;

    use super::eval_count_condition;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let probe = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let missing =
                    rules::Condition::ArgAmount(rules::ArgId("missing"), rules::exactly(1));
                assert!(!eval_count_condition(
                    &answers, &missing, &probe, None, false
                ));
            })
            .unwrap();
        Ok(())
    }
}
