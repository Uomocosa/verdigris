use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use crate::stack;

pub fn characteristics(
    answers: &rules::Rules,
    entity: Entity,
    look_back: bool,
) -> cards::Characteristics {
    let form = answers
        .entities
        .get(entity)
        .ok()
        .and_then(|found| found.get::<cards::Prototyped>())
        .copied()
        .map(|prototyped| vocabulary::terms::CastForm::Prototype(*prototyped))
        .or_else(|| {
            answers
                .entities
                .get(entity)
                .ok()
                .and_then(|found| found.get::<cards::Bestowed>())
                .copied()
                .map(|bestowed| vocabulary::terms::CastForm::Bestowed(*bestowed))
        })
        .or_else(|| {
            answers
                .entities
                .get(entity)
                .ok()
                .and_then(|found| found.get::<cards::SplitCast>())
                .copied()
                .map(|split| *split)
        })
        .unwrap_or_else(|| {
            if answers.is_on_stack(entity) {
                answers.announced_form(entity)
            } else {
                vocabulary::terms::CastForm::default()
            }
        });
    bevy::log::trace!(
        target: "verdigris::601.2a",
        ?entity,
        look_back,
        ?form,
        "characteristics in the prototyped or bestowed state if so, else the announced form on the stack, Normal elsewhere"
    );
    let mut characteristics = answers.characteristics_in_form(entity, look_back, form);
    if answers.is_on_stack(entity)
        && let Some(chosen) = answers
            .entities
            .get(entity)
            .ok()
            .and_then(|found| found.get::<stack::ChosenX>().copied())
        && let Some(definition) = answers.definitions.get(entity).ok()
    {
        characteristics.mana_value = characteristics
            .mana_value
            .saturating_add((*chosen).saturating_mul(definition.cost.variable));
    }
    characteristics
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::cards;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::terms;

    use super::characteristics;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.graveyard([THINK_TWICE])
                .hand([LIGHTNING_BOLT, LIGHTNING_BOLT])
                .mana_pool(mana![2, U, R]),
            P2,
        ]);
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        let [bolt, bolt_held] = game.player(p1).cards_in(HAND).exactly::<2>(LIGHTNING_BOLT)?;
        game.play([p1.cast_in_form(
            think_twice,
            terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0),
        )])?;
        let [flashback_on_stack] = game.stack().exactly::<1>(THINK_TWICE)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    characteristics(&answers, *bolt_on_stack, false).types,
                    vec![cards::CardType::Instant]
                );
                assert_eq!(
                    characteristics(&answers, *flashback_on_stack, false),
                    answers.characteristics_in_form(
                        *flashback_on_stack,
                        false,
                        terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0),
                    ),
                    "a stack spell's characteristics use its announced form"
                );
                assert_eq!(
                    characteristics(&answers, *bolt_held, false).types,
                    vec![cards::CardType::Instant],
                    "off the stack the printed card is still read as printed"
                );
            })
            .unwrap();
        Ok(())
    }
}
