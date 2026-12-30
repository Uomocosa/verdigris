use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use crate::zones;

pub fn eval_card_type(
    answers: &rules::Rules,
    card: cards::CardType,
    viewpoint: Option<Entity>,
    look_back: bool,
) -> bool {
    let Some(subject) = viewpoint else {
        return false;
    };
    if let Ok(found) = answers.entities.get(subject) {
        if look_back && let Some(last_known) = found.get::<zones::LastKnown>() {
            let result = last_known.characteristics.types.contains(&card);
            bevy::log::trace!(
                target: "verdigris::613.1d",
                ?subject,
                ?card,
                result,
                "eval card type from last known (603.10a)"
            );
            return result;
        }
        if found.contains::<cards::OnBattlefield>() {
            let result = answers.characteristics(subject, false).types.contains(&card);
            bevy::log::trace!(
                target: "verdigris::613.1d",
                ?subject,
                ?card,
                result,
                "eval card type from layered characteristics (613.1d)"
            );
            return result;
        }
        if answers.is_on_stack(subject) {
            let result = answers.characteristics(subject, false).types.contains(&card);
            bevy::log::trace!(
                target: "verdigris::601.2a",
                ?subject,
                ?card,
                result,
                "eval card type of a spell on the stack from its current characteristics (708.4)"
            );
            return result;
        }
    }
    let result = answers
        .definitions
        .get(subject)
        .is_ok_and(|definition| definition.type_line.types.contains(&card));
    bevy::log::trace!(
        target: "verdigris::613.1d",
        ?subject,
        ?card,
        result,
        "eval card type from printed types (no battlefield/stack marker)"
    );
    result
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::cards;
    use crate::rules;
    use crate::testing::*;

    use super::eval_card_type;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_card_type(
                    &answers,
                    cards::CardType::Creature,
                    Some(*bears),
                    false
                ));
                assert!(!eval_card_type(
                    &answers,
                    cards::CardType::Land,
                    Some(*bears),
                    false
                ));
                assert!(!eval_card_type(
                    &answers,
                    cards::CardType::Creature,
                    None,
                    false
                ));
            })
            .unwrap();
        Ok(())
    }
}
