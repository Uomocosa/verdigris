use bevy::prelude::Entity;
use magic_vocabulary::logic::event::Event;

use crate::rules;

#[rustfmt::skip]
pub fn special_action_condition_whys<E: Event>(
    answers: &rules::Rules,
    card: Entity,
    event: &E,
    condition: &rules::Condition,
    restrictions: &rules::SpecialActionRestrictions,
) -> Vec<rules::Why> {
    let mut why: Vec<rules::Why> = Vec::new();
    let push = |why: &mut Vec<rules::Why>, id: Option<magic_vocabulary::logic::RestrictionId>| {
        if let Some(id) = id
            && !why.contains(&rules::Why::Restriction(id))
        {
            why.push(rules::Why::Restriction(id));
        }
    };
    let mut pending: Vec<&rules::Condition> = vec![condition];
    while let Some(cond) = pending.pop() {
        match cond {
            rules::Condition::All(children) => {
                pending.extend(children.iter().rev());
            }
            rules::Condition::Any(children) => {
                if !answers.eval(cond, event, Some(card)) {
                    if children.iter().any(|child| matches!(child, rules::Condition::StepIs(_))) {
                        let id = restrictions.not_main_phase;
                        push(&mut why, id);
                    } else {
                        why.push(rules::Why::NotPerformable);
                    }
                }
            }
            leaf => {
                if !answers.eval(cond, event, Some(card)) {
                    let mut leaf = leaf;
                    while let rules::Condition::Of(_, inner) = leaf {
                        leaf = inner;
                    }
                    match leaf {
                        rules::Condition::ActivePlayer(_) => {
                            let id = restrictions.not_own_turn;
                            push(&mut why, id);
                        }
                        rules::Condition::StepIs(_) => {
                            let id = restrictions.not_main_phase;
                            push(&mut why, id);
                        }
                        rules::Condition::StackEmpty => {
                            let id = restrictions.stack_not_empty;
                            push(&mut why, id);
                        }
                        rules::Condition::CouldBeginToCast => {
                            let id = restrictions.cannot_begin_casting;
                            push(&mut why, id);
                        }
                        rules::Condition::HasDesignation(designation) => {
                            let id = restrictions
                                .designation
                                .filter(|(held, _)| held == designation)
                                .map(|(_, id)| id);
                            push(&mut why, id);
                        }
                        _ => why.push(rules::Why::NotPerformable),
                    }
                }
            }
        }
    }
    why
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;

    use super::special_action_condition_whys;

    #[test]
    fn test_usage() -> TestResult {
        let (mut combat, [q1, _q2]) = MockGame::builder()
            .turn(1, turns::Step::DeclareAttackers)
            .players([P1.hand([DJINN_OF_FOOLS_FALL]).mana_pool(mana![3, U]), P2]);
        let [djinn] = combat.player(q1).cards_in(HAND).exactly::<1>(DJINN_OF_FOOLS_FALL)?;
        combat.app.update();
        combat
            .read_rules(|answers, _legal| {
                let restrictions = rules::SpecialActionRestrictions {
                    not_own_turn: Some(events::plot::NOT_OWN_TURN),
                    not_main_phase: Some(events::plot::NOT_MAIN_PHASE),
                    stack_not_empty: Some(events::plot::STACK_NOT_EMPTY),
                    not_in_hand: Some(events::plot::NOT_IN_HAND),
                    not_owned: Some(events::plot::NOT_OWNED),
                    no_ability: events::plot::NO_PLOT_ABILITY,
                    cannot_pay: events::plot::CANNOT_PAY,
                    designation: None,
                    cannot_begin_casting: None,
                };
                let definition = answers.rules.definitions.get(*djinn).unwrap();
                let action = definition.special_actions().into_iter().next().unwrap();
                let condition = action.only_if.unwrap();
                assert_eq!(
                    special_action_condition_whys(
                        &answers.rules,
                        *djinn,
                        &events::Plot {
                            card: *djinn,
                            player: q1.id
                        },
                        &condition,
                        &restrictions,
                    ),
                    vec![rules::Why::Restriction(events::plot::NOT_MAIN_PHASE)],
                    "702.170a: the written main-phase condition decides, in combat it fails"
                );
            })
            .unwrap();
        Ok(())
    }
}
