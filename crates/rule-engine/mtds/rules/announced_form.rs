use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use crate::stack;
use magic_vocabulary::terms;

pub fn announced_form(answers: &rules::Rules, entity: Entity) -> terms::CastForm {
    if let Some(split) =
        answers.entities.get(entity).ok().and_then(|found| found.get::<cards::SplitCast>())
    {
        bevy::log::trace!(
            target: "verdigris::709.3",
            ?entity,
            form = ?*split,
            "announced form read from the spell’s split-cast marker"
        );
        return **split;
    }
    let marker = answers
        .entities
        .get(entity)
        .ok()
        .and_then(|found| found.get::<stack::CastWithAlternativeCost>());
    let form = marker.map_or(terms::CastForm::Normal, |alternative| {
        answers.definitions.get(entity).map_or(
            terms::CastForm::Alternative(alternative.id, alternative.instance),
            |definition| {
                terms::CastForm::for_alternative_cost(
                    definition,
                    alternative.id,
                    alternative.instance,
                )
            },
        )
    });
    bevy::log::trace!(
        target: "verdigris::601.2b",
        ?entity,
        ?form,
        "announced form read from the spell's alternative-cost marker"
    );
    form
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::announced_form;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS])
                .graveyard([THINK_TWICE])
                .hand([LIGHTNING_BOLT])
                .mana_pool(mana![2, U, R]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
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
                assert_eq!(announced_form(&answers, *bears), terms::CastForm::Normal);
                assert_eq!(
                    announced_form(&answers, *flashback_on_stack),
                    terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0)
                );
                assert_eq!(
                    announced_form(&answers, *bolt_on_stack),
                    terms::CastForm::Normal
                );
                assert!(!answers.is_on_stack(*bears));
                assert!(answers.is_on_stack(*bolt_on_stack));
                assert!(!answers.is_on_stack(*bolt));
            })
            .unwrap();
        Ok(())
    }
}
