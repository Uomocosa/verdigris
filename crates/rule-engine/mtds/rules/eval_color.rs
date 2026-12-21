use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use crate::zones;

pub fn eval_color(
    answers: &rules::Rules,
    color: cards::Color,
    viewpoint: Option<Entity>,
    look_back: bool,
) -> bool {
    viewpoint.is_some_and(|subject| {
        answers.entities.get(subject).is_ok_and(|found| {
            let last_known = look_back.then(|| found.get::<zones::LastKnown>()).flatten();
            let live = found.get::<cards::EffectiveColors>();
            bevy::log::trace!(
                target: "verdigris::613.1",
                ?subject,
                ?color,
                look_back,
                ?last_known,
                ?live,
                "color answer read"
            );
            if let Some(last_known) = last_known {
                return last_known.colors.contains(&color);
            }
            if answers.is_on_stack(subject) {
                return answers.characteristics(subject, false).colors.contains(&color);
            }
            live.is_some_and(|colors| colors.contains(&color))
        })
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::cards;
    use crate::rules;
    use crate::testing::*;

    use super::eval_color;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_color(
                    &answers,
                    cards::Color::Green,
                    Some(*bears),
                    false
                ));
                assert!(!eval_color(
                    &answers,
                    cards::Color::White,
                    Some(*bears),
                    false
                ));
                assert!(!eval_color(&answers, cards::Color::Green, None, false));
            })
            .unwrap();
        Ok(())
    }
}
