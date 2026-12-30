use bevy::prelude::Entity;

use crate::events;
use crate::players;
use crate::rules;
use crate::stack;

pub fn requirement_holds(
    answers: &rules::Rules,
    condition: &rules::Condition,
    spell: Entity,
    caster: players::PlayerId,
    paid_alternative: stack::PaidAlternative,
    paid_additional: stack::PaidAdditional<'_>,
) -> bool {
    match condition {
        rules::Condition::All(conditions) => conditions.iter().all(|condition| {
            answers.requirement_holds(condition, spell, caster, paid_alternative, paid_additional)
        }),
        rules::Condition::Any(conditions) => conditions.iter().any(|condition| {
            answers.requirement_holds(condition, spell, caster, paid_alternative, paid_additional)
        }),
        rules::Condition::Not(condition) => {
            !answers.requirement_holds(condition, spell, caster, paid_alternative, paid_additional)
        }
        _ => match stack::Paid::of(condition) {
            Some(stack::Paid::Alternative(id, instance)) => match paid_alternative {
                stack::PaidAlternative::Settled(paid) => {
                    paid == Some((id, instance))
                        || (instance == magic_vocabulary::terms::ANY_INSTANCE
                            && paid.is_some_and(|(paid_id, _)| paid_id == id))
                }
                stack::PaidAlternative::InWorld => answers.eval(
                    &rules::Condition::PaidAlternativeCost(id, instance),
                    &events::Cast { spell, caster },
                    Some(spell),
                ),
            },
            Some(stack::Paid::Additional(id, instance)) => match paid_additional {
                stack::PaidAdditional::Settled(paid) => {
                    paid.contains(&(id, instance))
                        || (instance == magic_vocabulary::terms::ANY_INSTANCE
                            && paid.iter().any(|(paid_id, _)| *paid_id == id))
                }
                stack::PaidAdditional::InWorld => answers.eval(
                    &rules::Condition::PaidAdditionalCost(id, instance),
                    &events::Cast { spell, caster },
                    Some(spell),
                ),
            },
            None => answers.eval(condition, &events::Cast { spell, caster }, Some(spell)),
        },
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::stack::{PaidAdditional, PaidAlternative};
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::requirement_holds;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let awake = terms::KeywordId("702.113a/awaken");
        let paid = magic_vocabulary::card_text::cost_of(awake).was_paid();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(requirement_holds(
                    &answers,
                    &paid,
                    *bears,
                    p1.id,
                    PaidAlternative::Settled(Some((awake, 0))),
                    PaidAdditional::InWorld,
                ));
                assert!(!requirement_holds(
                    &answers,
                    &paid,
                    *bears,
                    p1.id,
                    PaidAlternative::Settled(None),
                    PaidAdditional::InWorld,
                ));
                assert!(!requirement_holds(
                    &answers,
                    &(!paid.clone()),
                    *bears,
                    p1.id,
                    PaidAlternative::Settled(Some((awake, 0))),
                    PaidAdditional::InWorld,
                ));
                assert!(
                    requirement_holds(
                        &answers,
                        &rules::Condition::PaidAlternativeCost(awake, 0)
                            .of(terms::ArgRef::Arg(terms::ArgId("someone_else"))),
                        *bears,
                        p1.id,
                        PaidAlternative::Settled(Some((awake, 0))),
                        PaidAdditional::InWorld,
                    ),
                    "the Of subject is assumed to be the spell itself: a paid condition on another subject is read as the spell's payment"
                );
            })
            .unwrap();
        Ok(())
    }
}
