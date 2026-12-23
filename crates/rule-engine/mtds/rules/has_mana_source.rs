use crate::abilities;
use crate::cards;
use crate::players;
use crate::rules;

pub fn has_mana_source(answers: &rules::Rules, player: players::PlayerId) -> bool {
    answers.entities.iter().any(|entity| {
        let controlled_by_player =
            entity.get::<cards::Controller>().is_some_and(|controller| **controller == player);
        let on_battlefield = entity.contains::<cards::OnBattlefield>();
        let untapped = !entity.contains::<cards::Tapped>();
        if !(controlled_by_player && on_battlefield && untapped) {
            return false;
        }
        let characteristics = answers.characteristics(entity.id(), false);
        let has_mana_ability = characteristics
            .subtypes
            .iter_known()
            .any(|subtype| vocabulary::logic::LandType::from_subtype(subtype).is_some())
            || characteristics.activated_abilities.iter().any(|ability| {
                matches!(
                    ability,
                    abilities::ActivatedAbility::Mana { cost, .. }
                        if cost.permanent() == Some(abilities::PermanentActivation::Tap)
                )
            });
        bevy::log::trace!(
            target: "verdigris::605.3a",
            entity = ?entity.id(),
            ?player,
            controlled_by_player,
            on_battlefield,
            untapped,
            has_mana_ability,
            "mana source candidate"
        );
        has_mana_ability
    })
}

#[cfg(test)]
mod tests {
    use crate::testing::*;

    use super::has_mana_source;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([FOREST]), P2]);
        game.play([p1.pass_priority()])?;
        assert_eq!(
            game.read_rules(|answers, _legal| {
                assert!(has_mana_source(&answers.rules, p1.id));
                assert!(!has_mana_source(&answers.rules, p2.id));
            }),
            Some(())
        );
        Ok(())
    }
}
